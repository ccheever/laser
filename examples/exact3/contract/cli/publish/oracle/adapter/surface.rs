use super::{BakeError, CompileError};
use exact_plan::Plan;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::SystemTime,
};
/// Surface argument declaration, bound from K at adapter build time.
pub const SURFACE_ARGUMENTS_FILE: &str = include_str!("publish_surface_path.txt");

pub(super) fn arguments(
    app_root: &Path,
) -> Result<Option<BTreeMap<String, Vec<String>>>, CompileError> {
    let path = app_root.join(SURFACE_ARGUMENTS_FILE);
    let refused = |message: String| CompileError {
        pass: "analyze",
        id: "analyze-surface-declaration".into(),
        message,
        span: Default::default(),
        file: Some(path.as_path().into()),
        related: Box::new([]),
    };
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(refused(e.to_string())),
    };
    let mut tape = vec![0; bytes.len().max(2)];
    let mut doc = vec![0; bytes.len() + 128];
    let n = loop {
        let n = cli_k::cli_publish_json(&bytes, &mut tape, &mut doc).unwrap();
        if n == -2 {
            let mut message = [0; 256];
            let m = cli_k::cli_publish_parse_error(&bytes, tape[0], tape[1], &mut message).unwrap();
            return Err(refused(
                String::from_utf8(message[..m as usize].to_vec()).unwrap(),
            ));
        }
        if n >= 0 {
            break n as usize;
        }
        doc.resize(doc.len() * 2, 0);
    };
    let mut dst = vec![0; n];
    let m = cli_k::cli_surface_arguments(&doc[..n], &mut dst).unwrap();
    if m < 0 {
        return Err(refused(
            "expected surface names mapped to argument declarations with a `name` string".into(),
        ));
    }
    Ok(Some(
        serde_json::from_slice(&dst[..m as usize]).expect("K argument result"),
    ))
}

pub(super) fn keys(app_root: &Path) -> BTreeMap<String, BTreeMap<String, Vec<String>>> {
    let Ok(bytes) = std::fs::read(app_root.join(".shells/keys.json")) else {
        return Default::default();
    };
    let mut dst = vec![0; bytes.len() + 16];
    let mut tape = vec![0; bytes.len()];
    let n = cli_k::cli_surface_keys(&bytes, &mut tape, &mut dst).unwrap();
    if n <= 0 {
        return Default::default();
    }
    serde_json::from_slice(&dst[..n as usize]).expect("K key result")
}

pub(super) fn newer_rust(root: &Path) -> Option<PathBuf> {
    newer_rust_than(root, SURFACE_ARGUMENTS_FILE)
}
fn stamp(time: SystemTime) -> (u64, u32) {
    let ns = match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as i128,
        Err(e) => -(e.duration().as_nanos() as i128),
    };
    (
        (ns.div_euclid(1_000_000_000) as u64) ^ (1 << 63),
        ns.rem_euclid(1_000_000_000) as u32,
    )
}
pub(super) fn newer_rust_than(root: &Path, decl: &str) -> Option<PathBuf> {
    let mut state = [0u64; 9];
    state[0] = std::process::id().into();
    state[1] = 1;
    let mut reply = [0; 9];
    let mut request = [0; 9];
    let mut best = PathBuf::new();
    let mut path = PathBuf::new();
    let mut entry = None;
    let mut stack: Vec<std::fs::ReadDir> = Vec::new();
    loop {
        let status = cli_k::cli_surface_scan(
            &mut state,
            path.as_os_str().as_encoded_bytes(),
            best.as_os_str().as_encoded_bytes(),
            &reply,
            &mut request,
        ).unwrap();
        if status == 0 {
            return (state[7] != 0).then_some(best);
        }
        assert_eq!(status, 4);
        reply.fill(0);
        reply[..3].copy_from_slice(&request[..3]);
        match request[3] {
            44 | 48 => {
                let meta = if request[3] == 44 {
                    root.join(decl).metadata()
                } else {
                    std::fs::DirEntry::metadata(entry.as_ref().unwrap())
                };
                if let Ok(t) = meta.and_then(|m| m.modified()) {
                    let (sec, ns) = stamp(t);
                    reply[4] = sec;
                    reply[5] = ns.into();
                } else {
                    reply[3] = 1;
                }
            }
            45 => {
                let dir = if request[4] == 0 { root.join("logic") } else { path.clone() };
                match dir.read_dir() {
                    Ok(d) => stack.push(d),
                    Err(_) => reply[3] = 1,
                }
            }
            46 => match stack.last_mut().unwrap().next() {
                Some(Ok(e)) => {
                    path = e.path();
                    entry = Some(e);
                }
                Some(Err(_)) => reply[3] = 2,
                None => reply[3] = 1,
            },
            47 => reply[4] = u64::from(path.is_dir()),
            49 => best.clone_from(&path),
            50 => drop(stack.pop().unwrap()),
            _ => unreachable!(),
        }
    }
}

pub(super) fn shape(plan: &Plan) -> Result<(), BakeError> {
    for row in &plan.resources {
        let source = plan.str(row.source);
        let check = |literal, record, valid, used| {
            cli_k::cli_surface_shape(source.as_bytes(), literal, record, valid, used).unwrap()
        };
        if check(false, false, false, false) == 0 {
            continue;
        }
        let name = exact_plan_analysis::surface_record::surface_name(plan, row);
        let record = plan.type_(row.ty).kind == exact_plan::TypeKind::Record;
        let validation = exact_plan_analysis::canvas_performance::validate(plan, row.ty);
        let used = plan.surfaces.iter().any(|s| Some(plan.str(s.name)) == name);
        let reason = match check(name.is_some(), record, validation.is_ok(), used) {
            1 => format!("{source} takes exactly one string-literal surface name"),
            2 => format!("{source} must be `as shape` a record"),
            3 => validation.unwrap_err(),
            4 => format!("surface `{}` is not used by a canvas", name.unwrap()),
            5 => continue,
            _ => unreachable!(),
        };
        return Err(BakeError::Lint {
            site: None,
            id: "bake-surface-record",
            message: format!("resource `{}`: {reason}", plan.str(row.name)),
        });
    }
    Ok(())
}

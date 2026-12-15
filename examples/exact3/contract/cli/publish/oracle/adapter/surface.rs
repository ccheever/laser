use super::{BakeError, CompileError};
use exact_plan::Plan;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::SystemTime,
};
/// Surface argument declaration, bound from K at adapter build time.
pub const SURFACE_ARGUMENTS_FILE: &str = include_str!("publish_surface_path.txt");

type Args = BTreeMap<String, Vec<String>>;
type Keys = BTreeMap<String, Args>;

// Each host read completes exactly one K request. Only construct native
// return types after the whole projection succeeded.
fn read(root: &Path, keys: bool) -> Result<Option<(Args, Keys)>, CompileError> {
    let mut relative = [0; 64];
    let len =
        cli_k::cli_surface_read(keys, 0, &[], &mut [], &mut [], &mut [], &mut relative).unwrap();
    let path = root.join(std::str::from_utf8(&relative[..len as usize]).unwrap());
    let (state, input) = match std::fs::read(&path) {
        Ok(bytes) => (1, bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (2, Vec::new()),
        Err(e) => (3, e.to_string().into_bytes()),
    };
    let mut cap = input.len().max(256);
    loop {
        let mut rows = vec![0; cap];
        let mut doc = vec![0; cap];
        let mut projection = vec![0; cap];
        let mut strings = vec![0; cap];
        let n = cli_k::cli_surface_read(
            keys,
            state,
            &input,
            &mut rows,
            &mut doc,
            &mut projection,
            &mut strings,
        )
        .unwrap();
        match n {
            -1 => {
                cap *= 2;
                continue;
            }
            -3 => return Ok(None),
            -2 => {
                return Err(CompileError {
                    pass: "analyze",
                    id: "analyze-surface-declaration".into(),
                    message: String::from_utf8(strings[..rows[0] as usize].to_vec()).unwrap(),
                    span: Default::default(),
                    file: Some(path.as_path().into()),
                    related: Box::new([]),
                });
            }
            _ => {}
        }
        let mut args = Args::new();
        let mut actions = Keys::new();
        let mut surface = None;
        let mut list = None;
        for row in rows[..n as usize].chunks_exact(3) {
            let a = row[1] as usize;
            let text = String::from_utf8(strings[a..a + row[2] as usize].to_vec()).unwrap();
            match row[0] {
                1 if keys => {
                    surface = Some(text.clone());
                    actions.insert(text, Args::new());
                }
                1 => {
                    list = Some(text.clone());
                    args.insert(text, vec![]);
                }
                2 => {
                    list = Some(text.clone());
                    actions
                        .get_mut(surface.as_ref().unwrap())
                        .unwrap()
                        .insert(text, vec![]);
                }
                3 => {
                    let map = if keys {
                        actions.get_mut(surface.as_ref().unwrap()).unwrap()
                    } else {
                        &mut args
                    };
                    map.get_mut(list.as_ref().unwrap()).unwrap().push(text);
                }
                _ => unreachable!(),
            }
        }
        return Ok(Some((args, actions)));
    }
}

pub(super) fn arguments(app_root: &Path) -> Result<Option<Args>, CompileError> {
    Ok(read(app_root, false)?.map(|v| v.0))
}
pub(super) fn keys(app_root: &Path) -> Keys {
    read(app_root, true)
        .unwrap()
        .map(|v| v.1)
        .unwrap_or_default()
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
        )
        .unwrap();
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
                let dir = if request[4] == 0 {
                    root.join("logic")
                } else {
                    path.clone()
                };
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
        let mut step = 0;
        let mut ok = false;
        let mut literal = "";
        let mut value = String::new();
        let mut surfaces = plan.surfaces.iter();
        let source = plan.str(row.source);
        let resource = plan.str(row.name);
        loop {
            let mut dst = vec![0; source.len() + resource.len() + literal.len() + value.len() + 96];
            let n = cli_k::cli_surface_resource(
                step,
                ok,
                source.as_bytes(),
                resource.as_bytes(),
                literal.as_bytes(),
                value.as_bytes(),
                &mut dst,
            )
            .unwrap();
            match n {
                0 => break,
                1 => {
                    let name = exact_plan_analysis::surface_record::surface_name(plan, row);
                    ok = name.is_some();
                    literal = name.unwrap_or("");
                }
                2 => ok = plan.type_(row.ty).kind == exact_plan::TypeKind::Record,
                3 => {
                    let result = exact_plan_analysis::canvas_performance::validate(plan, row.ty);
                    ok = result.is_ok();
                    value = result.err().unwrap_or_default();
                }
                4 => {
                    let next = surfaces.next();
                    ok = next.is_some();
                    value = next.map(|s| plan.str(s.name)).unwrap_or("").to_owned();
                }
                _ => {
                    return Err(BakeError::Lint {
                        site: None,
                        id: "bake-surface-record",
                        message: String::from_utf8(dst[..usize::try_from(n - 4).unwrap()].to_vec())
                            .unwrap(),
                    });
                }
            }
            step = n as u32;
        }
    }
    Ok(())
}

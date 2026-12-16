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

type Maps = Result<Option<(Args, Keys)>, CompileError>;

fn refusal(path: &Path, message: String) -> CompileError {
    let mut words = [0; 6];
    assert_eq!(cli_k::cli_surface_failure(false, &mut words).unwrap(), 0);
    crate::publication::diagnostic::error(words, message, &[path])
}

// No K slice can describe a wider document. Keep the original I/O snapshot
// (including path and byte offsets) for this explicitly partial Rust path.
fn wide(path: &Path, keys: bool, bytes: &[u8]) -> Maps {
    cli_k::discard(keys as usize);
    if keys {
        return Ok(Some((
            Args::new(),
            serde_json::from_slice(bytes).unwrap_or_default(),
        )));
    }
    let json: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| refusal(path, e.to_string()))?;
    let args = json.as_object().and_then(|surfaces| {
        surfaces
            .iter()
            .map(|(name, args)| {
                let fields: Option<Vec<_>> = args
                    .as_array()?
                    .iter()
                    .map(|arg| Some(arg.get("name")?.as_str()?.to_owned()))
                    .collect();
                Some((name.clone(), fields?))
            })
            .collect::<Option<Args>>()
    });
    args.map(|a| Some((a, Keys::new()))).ok_or_else(|| {
        refusal(
            path,
            "expected surface names mapped to argument declarations with a `name` string".into(),
        )
    })
}

fn loan<T: Default + Clone>(size: usize) -> Option<Vec<T>> {
    let mut v = Vec::new();
    v.try_reserve_exact(size).ok()?;
    v.resize(size, T::default());
    Some(v)
}

const ABI_LIMIT: usize = u32::MAX as usize;
fn capacity(input: usize, previous: usize, limit: usize) -> Option<usize> {
    let ceiling = input.saturating_mul(8).saturating_add(256).min(limit);
    let next = if previous == 0 {
        input.max(256)
    } else {
        previous.saturating_mul(2)
    };
    (input <= limit && previous < ceiling).then_some(next.min(ceiling))
}

fn read(root: &Path, keys: bool) -> Maps {
    let mut relative = [0; 64];
    let name = cli_k::cli_surface_read(keys, 0, &[], &mut [], &mut [], &mut [], &mut relative)
        .ok()
        .and_then(|n| relative.get(..usize::try_from(n).ok()?))
        .and_then(|b| std::str::from_utf8(b).ok())
        .ok_or_else(|| refusal(root, "invalid surface path request".into()))?;
    let path = root.join(name);
    let (state, input) = match std::fs::read(&path) {
        Ok(bytes) => (1, bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (2, Vec::new()),
        Err(e) => (3, e.to_string().into_bytes()),
    };
    decode(
        &path,
        keys,
        state,
        &input,
        ABI_LIMIT,
        cli_k::cli_surface_read,
    )
}

fn decode(
    path: &Path,
    keys: bool,
    state: u32,
    input: &[u8],
    limit: usize,
    mut call: impl FnMut(
        bool,
        u32,
        &[u8],
        &mut [u32],
        &mut [u8],
        &mut [u8],
        &mut [u8],
    ) -> Result<i64, cli_k::LaserError>,
) -> Maps {
    if state == 1 && input.len() > limit {
        return wide(path, keys, input);
    }
    let invalid = || {
        cli_k::discard(keys as usize);
        refusal(path, "invalid surface projection".into())
    };
    let mut previous = 0;
    while let Some(cap) = capacity(input.len(), previous, limit) {
        previous = cap;
        let (Some(mut rows), Some(mut doc), Some(mut projection), Some(mut strings)) =
            (loan(cap), loan(cap), loan(cap), loan(cap))
        else {
            break;
        };
        let n = call(
            keys,
            state,
            input,
            &mut rows,
            &mut doc,
            &mut projection,
            &mut strings,
        )
        .map_err(|_| invalid())?;
        match n {
            -1 => continue,
            -3 => return Ok(None),
            -2 => {
                let bytes = strings.get(..rows[0] as usize).ok_or_else(invalid)?;
                return Err(refusal(
                    path,
                    String::from_utf8(bytes.to_vec()).map_err(|_| invalid())?,
                ));
            }
            n if n < 0 || n as usize > rows.len() || n % 3 != 0 => return Err(invalid()),
            _ => {}
        }
        let mut args = Args::new();
        let mut actions = Keys::new();
        let mut surface = None;
        let mut list = None;
        for row in rows[..n as usize].chunks_exact(3) {
            let a = row[1] as usize;
            let end = a.checked_add(row[2] as usize).ok_or_else(invalid)?;
            let bytes = strings.get(a..end).ok_or_else(invalid)?;
            let text = String::from_utf8(bytes.to_vec()).map_err(|_| invalid())?;
            match row[0] {
                1 if keys => {
                    list = None;
                    surface = Some(text.clone());
                    actions.insert(text, Args::new());
                }
                1 => {
                    list = Some(text.clone());
                    args.insert(text, vec![]);
                }
                2 if keys => {
                    list = Some(text.clone());
                    actions
                        .get_mut(surface.as_ref().ok_or_else(invalid)?)
                        .ok_or_else(invalid)?
                        .insert(text, vec![]);
                }
                3 => {
                    let map = if keys {
                        actions
                            .get_mut(surface.as_ref().ok_or_else(invalid)?)
                            .ok_or_else(invalid)?
                    } else {
                        &mut args
                    };
                    map.get_mut(list.as_ref().ok_or_else(invalid)?)
                        .ok_or_else(invalid)?
                        .push(text);
                }
                _ => return Err(invalid()),
            }
        }
        return Ok(Some((args, actions)));
    }
    Err(invalid())
}

pub(super) fn arguments(app_root: &Path) -> Result<Option<Args>, CompileError> {
    Ok(read(app_root, false)?.map(|v| v.0))
}
pub(super) fn keys(app_root: &Path) -> Keys {
    read(app_root, true)
        .ok()
        .flatten()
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

#[path = "publish_plan_loan.rs"]
mod loan;

fn lint(message: String) -> BakeError {
    let mut words = [0; 6];
    assert_eq!(cli_k::cli_surface_failure(true, &mut words).unwrap(), 0);
    assert_eq!(words[0], 3);
    assert_eq!(&words[2..], &[0, 0, u32::MAX, 0]);
    BakeError::Lint {
        site: None,
        id: crate::publication::diagnostic::IDS[words[1] as usize],
        message,
    }
}
fn fallback_shape(plan: &Plan) -> Result<(), BakeError> {
    cli_k::discard(2);
    wide_shape(plan).map_err(|error| match error {
        BakeError::Lint { message, .. } => lint(message),
        other => other,
    })
}

pub(super) fn shape(plan: &Plan) -> Result<(), BakeError> {
    shape_with(plan, ABI_LIMIT, cli_k::cli_surface_plan)
}

fn shape_extent(plan: &Plan) -> u128 {
    124u128
        + plan
            .strings
            .iter()
            .map(|s| s.len() as u128 + 4)
            .sum::<u128>()
        + 20 * plan.types.len() as u128
        + 8 * plan.fields.len() as u128
        + 32 * plan.resources.len() as u128
        + 8 * plan.args.len() as u128
        + 12 * plan.derives.len() as u128
        + plan.code.len() as u128
        + 4 * plan.surfaces.len() as u128
}

fn shape_with(
    plan: &Plan,
    limit: usize,
    mut call: impl FnMut(&[u8], &mut [u8], &mut [u8]) -> Result<i64, cli_k::LaserError>,
) -> Result<(), BakeError> {
    // Guard the packed table extent before narrowing any offset.
    if shape_extent(plan) > limit as u128 {
        return fallback_shape(plan);
    }
    let invalid = || {
        cli_k::discard(2);
        lint("invalid surface plan reply".into())
    };
    let doc = loan::surface_loan(plan);
    let mut previous = 0;
    while let Some(cap) = capacity(doc.len(), previous, limit) {
        let size = if previous == 0 { 256.min(limit) } else { cap };
        previous = size;
        let mut dst = loan(size).ok_or_else(invalid)?;
        let mut detail = loan(size).ok_or_else(invalid)?;
        match call(&doc, &mut detail, &mut dst).map_err(|_| invalid())? {
            0 => return Ok(()),
            -1 => continue,
            n => {
                let len = usize::try_from(n).map_err(|_| invalid())?;
                let bytes = dst.get(..len).ok_or_else(invalid)?;
                return Err(lint(
                    String::from_utf8(bytes.to_vec()).map_err(|_| invalid())?,
                ));
            }
        }
    }
    Err(invalid())
}

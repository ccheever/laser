//! @ref LLP 0001.002#91-capabilities-as-values — directory authority is anchored and can only narrow
use super::{arg, cap};
use crate::{
    fault::{RuntimeResult, Trap},
    value::*,
    world::World,
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

fn error(tag: usize) -> Value {
    Value::Enum {
        def: FS_ERROR,
        variant: tag,
        payload: vec![],
    }
}
fn io_error(e: std::io::Error) -> Value {
    let tag = match e.kind() {
        std::io::ErrorKind::NotFound => 0,
        std::io::ErrorKind::PermissionDenied => 1,
        std::io::ErrorKind::AlreadyExists => 2,
        std::io::ErrorKind::NotADirectory => 4,
        _ => 5,
    };
    Value::Enum {
        def: FS_ERROR,
        variant: tag,
        payload: if tag == 5 {
            vec![Value::string(e.to_string())]
        } else {
            vec![]
        },
    }
}
fn relative(name: &str) -> Result<String, Value> {
    if name.starts_with('/') || name.contains('\0') || name.contains('\\') {
        return Err(error(3));
    }
    let mut parts = vec![];
    for part in name.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err(error(3));
                }
            }
            _ => parts.push(part),
        }
    }
    Ok(parts.join("/"))
}
fn join(base: &str, name: &str) -> String {
    if name.is_empty() {
        base.into()
    } else {
        format!("{}/{name}", base.trim_end_matches('/'))
    }
}
fn absolute_fake(path: &str) -> Result<String, Value> {
    Ok(join("/", &relative(path.trim_start_matches('/'))?))
}

pub(super) fn invoke(
    world: &mut World,
    task: TaskId,
    name: &str,
    args: &[Value],
) -> RuntimeResult<Value> {
    let (_, method) = name.split_once('.').unwrap();
    if name.starts_with("fs.") {
        let cap = cap(arg(args, 0)?, CapKind::Fs)?;
        world.effect(task, cap, method, &args[1..]);
        let host = world.caps[cap.set].host_epoch.is_some();
        let path = arg(args, 1)?.as_str()?;
        if method == "seed" {
            if host {
                return Err(Trap::new("E_FORGED_CAPABILITY", "seed requires fake Fs"));
            }
            let path = absolute_fake(path).map_err(|_| Trap::type_error("anchored seed path"))?;
            let data = arg(args, 2)?.as_bytes()?.to_vec();
            let files = &mut world.caps[cap.set].files;
            let mut parent = Path::new(&path).parent();
            while let Some(p) = parent {
                files
                    .entry(p.to_string_lossy().into_owned())
                    .or_insert(None);
                parent = p.parent();
            }
            files.insert(path, Some(data));
            return Ok(Value::Unit);
        }
        let result = if host {
            // A root must be explicit; never silently resolve it against process cwd.
            if !Path::new(path).is_absolute() {
                Err(error(3))
            } else {
                std::fs::canonicalize(path).map_err(io_error).and_then(|p| {
                    if p.is_dir() {
                        Ok(p.to_string_lossy().into_owned())
                    } else {
                        Err(error(4))
                    }
                })
            }
        } else {
            absolute_fake(path).and_then(|p| match world.caps[cap.set].files.get(&p) {
                Some(None) => Ok(p),
                Some(Some(_)) => Err(error(4)),
                None => Err(error(0)),
            })
        };
        return Ok(match result {
            Ok(path) => Value::ok(Value::Dir {
                cap,
                path,
                write: method == "write_dir",
            }),
            Err(e) => Value::err(e),
        });
    }
    let Value::Dir { cap, path, write } = arg(args, 0)? else {
        return Err(Trap::type_error("Dir"));
    };
    let (cap, path, write) = (*cap, path.clone(), *write);
    world.effect(task, cap, method, &args[1..]);
    if method == "read_only" {
        return Ok(Value::Dir {
            cap,
            path,
            write: false,
        });
    }
    if matches!(method, "write" | "create" | "remove") && !write {
        return Ok(Value::err(error(1)));
    }
    let name = if method == "list" {
        ""
    } else {
        arg(args, 1)?.as_str()?
    };
    let relative = match relative(name) {
        Ok(p) => p,
        Err(e) => return Ok(Value::err(e)),
    };
    let target = join(&path, &relative);
    let result = if world.caps[cap.set].host_epoch.is_some() {
        host(world, cap, &path, &target, write, method, args)
    } else {
        fake(world, cap, &path, &target, write, method, args)
    }?;
    Ok(match result {
        Ok(value) => Value::ok(value),
        Err(e) => Value::err(e),
    })
}
fn metadata(world: &mut World, size: usize, is_dir: bool) -> Value {
    world.heap.frozen(Value::Record {
        def: world.type_def("Metadata", METADATA),
        fields: vec![
            ("size".into(), Value::size(size)),
            ("is_dir".into(), Value::Bool(is_dir)),
        ],
    })
}
fn fake(
    world: &mut World,
    cap: CapRef,
    base: &str,
    target: &str,
    write: bool,
    method: &str,
    args: &[Value],
) -> RuntimeResult<Result<Value, Value>> {
    let files = &mut world.caps[cap.set].files;
    let parent = Path::new(target)
        .parent()
        .map(|p| p.to_string_lossy().into_owned());
    if let Some(parent) = parent {
        if !matches!(files.get(&parent), Some(None)) {
            return Ok(Err(error(if files.contains_key(&parent) { 4 } else { 0 })));
        }
    }
    Ok(match method {
        "read" => match files.get(target) {
            Some(Some(data)) => Ok(Value::Bytes(data.clone().into())),
            Some(None) => Err(error(4)),
            None => Err(error(0)),
        },
        "write" => {
            if matches!(files.get(target), Some(None)) {
                Err(error(4))
            } else {
                files.insert(target.into(), Some(arg(args, 2)?.as_bytes()?.to_vec()));
                Ok(Value::Unit)
            }
        }
        "create" => {
            if files.contains_key(target) {
                Err(error(2))
            } else {
                files.insert(target.into(), Some(vec![]));
                Ok(Value::Unit)
            }
        }
        "remove" => {
            if target == base {
                Err(error(3))
            } else if matches!(files.get(target), Some(None))
                && files.keys().any(|p| p.starts_with(&format!("{target}/")))
            {
                Err(error(1))
            } else if files.remove(target).is_some() {
                Ok(Value::Unit)
            } else {
                Err(error(0))
            }
        }
        "list" => {
            let prefix = format!("{}/", base.trim_end_matches('/'));
            let names: BTreeSet<_> = files
                .keys()
                .filter_map(|p| p.strip_prefix(&prefix))
                .filter(|p| !p.is_empty())
                .filter_map(|p| p.split('/').next())
                .map(Value::string)
                .map(|v| v.display())
                .collect();
            Ok(Value::List(names.into_iter().map(Value::string).collect()))
        }
        "metadata" => match files.get(target) {
            Some(data) => {
                let size = data.as_ref().map(Vec::len).unwrap_or(0);
                let dir = data.is_none();
                Ok(metadata(world, size, dir))
            }
            None => Err(error(0)),
        },
        "sub" => match files.get(target) {
            Some(None) => Ok(Value::Dir {
                cap,
                path: target.into(),
                write,
            }),
            Some(Some(_)) => Err(error(4)),
            None => Err(error(0)),
        },
        _ => return Err(Trap::unsupported(method)),
    })
}
fn anchored(base: &Path, target: &Path) -> Result<PathBuf, Value> {
    let resolved = if target.exists() {
        std::fs::canonicalize(target).map_err(io_error)?
    } else {
        let parent = target.parent().ok_or_else(|| error(3))?;
        std::fs::canonicalize(parent)
            .map_err(io_error)?
            .join(target.file_name().ok_or_else(|| error(3))?)
    };
    if resolved.starts_with(base) {
        Ok(resolved)
    } else {
        Err(error(3))
    }
}
fn host(
    world: &mut World,
    cap: CapRef,
    base: &str,
    target: &str,
    write: bool,
    method: &str,
    args: &[Value],
) -> RuntimeResult<Result<Value, Value>> {
    let target = match anchored(Path::new(base), Path::new(target)) {
        Ok(p) => p,
        Err(e) => return Ok(Err(e)),
    };
    Ok(match method {
        "read" => std::fs::read(target)
            .map(|b| Value::Bytes(b.into()))
            .map_err(io_error),
        "write" => std::fs::write(target, arg(args, 2)?.as_bytes()?)
            .map(|_| Value::Unit)
            .map_err(io_error),
        "create" => std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(target)
            .map(|_| Value::Unit)
            .map_err(io_error),
        "remove" => {
            if target == Path::new(base) {
                Err(error(3))
            } else if target.is_dir() {
                std::fs::remove_dir(target)
                    .map(|_| Value::Unit)
                    .map_err(io_error)
            } else {
                std::fs::remove_file(target)
                    .map(|_| Value::Unit)
                    .map_err(io_error)
            }
        }
        "list" => std::fs::read_dir(target)
            .and_then(|entries| {
                entries
                    .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
                    .collect::<Result<Vec<_>, _>>()
            })
            .map(|mut entries| {
                entries.sort();
                Value::List(entries.into_iter().map(Value::string).collect())
            })
            .map_err(io_error),
        "metadata" => std::fs::metadata(target)
            .map(|m| {
                metadata(
                    world,
                    if m.is_dir() { 0 } else { m.len() as usize },
                    m.is_dir(),
                )
            })
            .map_err(io_error),
        "sub" => {
            if target.is_dir() {
                Ok(Value::Dir {
                    cap,
                    path: target.to_string_lossy().into_owned(),
                    write,
                })
            } else {
                Err(error(if target.exists() { 4 } else { 0 }))
            }
        }
        _ => return Err(Trap::unsupported(method)),
    })
}

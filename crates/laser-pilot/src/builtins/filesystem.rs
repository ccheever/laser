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

pub(super) fn error(tag: usize) -> Value {
    Value::Enum {
        def: FS_ERROR,
        variant: tag,
        payload: vec![],
    }
}
pub(super) fn io_error(e: std::io::Error) -> Value {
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
            super::host_read::read_dir(path).map(|dir| {
                (
                    dir.path.to_string_lossy().into_owned(),
                    Some(std::sync::Arc::new(dir)),
                )
            })
        } else {
            absolute_fake(path).and_then(|p| match world.caps[cap.set].files.get(&p) {
                Some(None) => Ok((p, None)),
                Some(Some(_)) => Err(error(4)),
                None => Err(error(0)),
            })
        };
        return Ok(match result {
            Ok((path, host)) => Value::ok(Value::Dir {
                host,
                cap,
                path,
                write: method == "write_dir",
            }),
            Err(e) => Value::err(e),
        });
    }
    let Value::Dir {
        cap,
        path,
        write,
        host: pinned,
    } = arg(args, 0)?
    else {
        return Err(Trap::type_error("Dir"));
    };
    let (cap, path, write) = (*cap, path.clone(), *write);
    world.effect(task, cap, method, &args[1..]);
    if method == "read_only" {
        return Ok(Value::Dir {
            cap,
            path,
            write: false,
            host: pinned.clone(),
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
        if matches!(method, "read" | "open_read" | "sub") {
            let dir = pinned
                .as_ref()
                .ok_or_else(|| Trap::type_error("pinned Dir"))?;
            let result = if method == "read" {
                super::host_read::read(dir, name).map(|bytes| Value::Bytes(bytes.into()))
            } else if method == "sub" {
                super::host_read::resolve_at(dir, name).and_then(|(file, path)| {
                    if !file.metadata().map_err(io_error)?.is_dir() {
                        return Err(error(4));
                    }
                    let pinned = super::host_read::Dir {
                        root: std::sync::Arc::new(file),
                        path: path.clone(),
                    };
                    Ok(Value::Dir {
                        cap,
                        path: path.to_string_lossy().into_owned(),
                        write,
                        host: Some(std::sync::Arc::new(pinned)),
                    })
                })
            } else {
                super::host_read::resolve(dir, name)
                    .and_then(super::host_read::regular)
                    .map(|file| super::read_file::open(world, task, cap, file))
            };
            return Ok(match result {
                Ok(v) => Value::ok(v),
                Err(e) => Value::err(e),
            });
        }
        host(world, &path, &target, method, args)
    } else {
        fake(world, task, cap, &path, &target, write, method, args)
    }?;
    Ok(match result {
        Ok(value) => Value::ok(value),
        Err(e) => Value::err(e),
    })
}
pub(super) fn message_error(message: &str) -> Value {
    Value::Enum {
        def: FS_ERROR,
        variant: 5,
        payload: vec![Value::string(message)],
    }
}
pub(super) fn directory_error() -> Value {
    Value::Enum {
        def: FS_ERROR,
        variant: 5,
        payload: vec![Value::string("cannot read a directory")],
    }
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
    task: TaskId,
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
        "open_read" => match files.get(target) {
            Some(Some(data)) => {
                let data = data.clone();
                Ok(super::read_file::open(
                    world,
                    task,
                    cap,
                    std::io::Cursor::new(data),
                ))
            }
            Some(None) => Err(directory_error()),
            None => Err(error(0)),
        },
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
                host: None,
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
    base: &str,
    target: &str,
    method: &str,
    args: &[Value],
) -> RuntimeResult<Result<Value, Value>> {
    let target = match anchored(Path::new(base), Path::new(target)) {
        Ok(p) => p,
        Err(e) => return Ok(Err(e)),
    };
    Ok(match method {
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
        _ => return Err(Trap::unsupported(method)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn host_paths_are_anchored_and_symlinks_cannot_escape() {
        // Each invocation owns its directory; no fixed path or shared temp state.
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let index = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .join(format!("pilot-fs-{}-{index}", std::process::id()));
        std::fs::create_dir_all(root.join("inside/sub")).unwrap();
        std::fs::write(root.join("outside"), b"outside").unwrap();
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(root.clone());
        let mut world = World::default();
        world.fresh_caps(true);
        let cap = Value::Cap(CapRef {
            set: 0,
            kind: CapKind::Fs,
        });
        let result = invoke(
            &mut world,
            0,
            "fs.write_dir",
            &[
                cap.clone(),
                Value::string(root.join("inside").to_string_lossy().into_owned()),
            ],
        )
        .unwrap();
        let Value::Enum { payload, .. } = result else {
            panic!()
        };
        let dir = payload[0].clone();
        assert!(
            invoke(
                &mut world,
                0,
                "dir.write",
                &[
                    dir.clone(),
                    Value::string("sub/file"),
                    Value::Bytes(b"value".to_vec().into())
                ]
            )
            .unwrap()
                == Value::ok(Value::Unit)
        );
        let read = invoke(
            &mut world,
            0,
            "dir.read",
            &[dir.clone(), Value::string("sub/file")],
        )
        .unwrap();
        assert_eq!(read, Value::ok(Value::Bytes(b"value".to_vec().into())));
        assert!(
            invoke(
                &mut world,
                0,
                "dir.read",
                &[dir.clone(), Value::string("../outside")]
            )
            .unwrap()
            .is_err()
        );
        assert!(
            invoke(
                &mut world,
                0,
                "fs.read_dir",
                &[cap, Value::string("relative")]
            )
            .unwrap()
            .is_err()
        );
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("outside"), root.join("inside/link")).unwrap();
            assert!(
                invoke(&mut world, 0, "dir.read", &[dir, Value::string("link")])
                    .unwrap()
                    .is_err()
            );
        }
    }
}

#[cfg(test)]
mod streaming_tests {
    use super::*;
    fn ok(value: Value) -> Value {
        let Value::Enum {
            variant: 0,
            mut payload,
            ..
        } = value
        else {
            panic!("{value:?}")
        };
        payload.remove(0)
    }
    #[test]
    fn streaming_pins_root_and_rejects_leave_then_reenter() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .join(format!("pilot-pinned-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("inside/sub")).unwrap();
        std::fs::create_dir_all(root.join("secret")).unwrap();
        std::fs::write(root.join("inside/file"), b"allowed").unwrap();
        std::fs::write(root.join("secret/file"), b"secret").unwrap();
        std::os::unix::fs::symlink("..", root.join("inside/up")).unwrap();
        let mut world = World::default();
        world.fresh_caps(true);
        let cap = Value::Cap(CapRef {
            set: 0,
            kind: CapKind::Fs,
        });
        let dir = ok(invoke(
            &mut world,
            0,
            "fs.read_dir",
            &[cap, Value::string(root.join("inside").to_str().unwrap())],
        )
        .unwrap());
        for method in ["dir.read", "dir.open_read"] {
            assert_eq!(
                invoke(
                    &mut world,
                    0,
                    method,
                    &[dir.clone(), Value::string("up/inside/file")]
                )
                .unwrap(),
                Value::err(error(3))
            );
        }
        std::fs::rename(root.join("inside"), root.join("pinned")).unwrap();
        std::os::unix::fs::symlink(
            root.join("secret").canonicalize().unwrap(),
            root.join("inside"),
        )
        .unwrap();
        assert_eq!(
            invoke(
                &mut world,
                0,
                "dir.read",
                &[dir.clone(), Value::string("file")]
            )
            .unwrap(),
            Value::ok(Value::Bytes(b"allowed".to_vec().into()))
        );
        let file = ok(invoke(
            &mut world,
            0,
            "dir.open_read",
            &[dir, Value::string("file")],
        )
        .unwrap());
        assert_eq!(
            super::super::read_file::invoke(
                &mut world,
                0,
                "read_file.read",
                &mut [file, Value::size(100)]
            )
            .unwrap(),
            Value::ok(Value::Bytes(b"allowed".to_vec().into()))
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn host_observes_append_after_eof() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .join(format!("pilot-append-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("file"), b"one").unwrap();
        let mut world = World::default();
        world.fresh_caps(true);
        let cap = Value::Cap(CapRef {
            set: 0,
            kind: CapKind::Fs,
        });
        let dir = ok(invoke(
            &mut world,
            0,
            "fs.read_dir",
            &[cap, Value::string(root.to_str().unwrap())],
        )
        .unwrap());
        let file = ok(invoke(
            &mut world,
            0,
            "dir.open_read",
            &[dir, Value::string("file")],
        )
        .unwrap());
        let line = |world: &mut World| {
            super::super::read_file::invoke(world, 0, "read_file.read_line", &mut [file.clone()])
                .unwrap()
        };
        assert_eq!(
            line(&mut world),
            Value::ok(Value::some(Value::Bytes(b"one".to_vec().into())))
        );
        assert_eq!(line(&mut world), Value::ok(Value::none()));
        use std::io::Write;
        std::fs::OpenOptions::new()
            .append(true)
            .open(root.join("file"))
            .unwrap()
            .write_all(b"\ntwo\n")
            .unwrap();
        assert_eq!(
            line(&mut world),
            Value::ok(Value::some(Value::Bytes(vec![].into())))
        );
        assert_eq!(
            line(&mut world),
            Value::ok(Value::some(Value::Bytes(b"two".to_vec().into())))
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}

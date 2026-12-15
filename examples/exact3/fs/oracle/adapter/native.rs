use super::*;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

fn id(ids: &mut Vec<u64>, m: Metadata) {
    ids.extend([m.dev(), m.ino()]);
}
fn stops(ctx: &FsContext) -> Vec<u64> {
    let mut ids = Vec::new();
    for grant in ctx.grants.iter() {
        let Grant::FsWrite(prefix) = grant else {
            continue;
        };
        let s = grants::spelling(prefix);
        let home = ctx.roots.and_then(|r| r.home.as_ref());
        let path = match efs_root_target(s.as_bytes(), home.is_some()).unwrap() {
            1 => PathBuf::from(s),
            offset @ 6 => home.unwrap().join(&s[offset as usize..]),
            _ => continue,
        };
        if let Ok(m) = path.metadata() {
            id(&mut ids, m)
        }
    }
    if let Some(d) = ctx.directories {
        for f in d.roots.iter().flatten() {
            if let Ok(m) = f.metadata() {
                id(&mut ids, m)
            }
        }
    }
    ids
}
fn owned(dir: &File, entry: &Path) -> io::Result<bool> {
    let user = unsafe { libc::geteuid() } as u64;
    let mut action = efs_link_owner(1, dir.metadata()?.uid() as u64, user, false).unwrap();
    if action == 2 {
        let r = unsafe {
            libc::faccessat(dir.as_raw_fd(), c".".as_ptr(), libc::W_OK, libc::AT_EACCESS)
        };
        let denied = r != 0
            && matches!(
                io::Error::last_os_error().raw_os_error(),
                Some(libc::EACCES | libc::EROFS)
            );
        action = efs_link_owner(2, 0, user, denied).unwrap();
    }
    if action == 3 {
        let m = std::fs::symlink_metadata(entry)?;
        action = efs_link_owner(3, m.uid() as u64, user, false).unwrap();
    }
    Ok(action != 0)
}
fn relative(dir: &File, name: &OsStr) -> io::Result<File> {
    let name = CString::new(name.as_bytes())?;
    // Directory only, one component supplied by the K cursor.
    unsafe {
        let fd = libc::openat(
            dir.as_raw_fd(),
            name.as_ptr(),
            libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
        );
        check(fd)?;
        Ok(File::from_raw_fd(fd))
    }
}
pub(crate) fn reach(
    line: &Path,
    ids: &[u64],
    protected: Option<&[PathBuf]>,
    request: &str,
    family: u32,
) -> io::Result<(File, PathBuf, String)> {
    let mut dir = File::open("/")?;
    let mut at = PathBuf::from("/");
    let mut todo = line.as_os_str().as_bytes().to_vec();
    let mut state = [0; 2];
    loop {
        let m = dir.metadata()?;
        let action = efs_reach_action(&todo, ids, m.dev(), m.ino()).unwrap();
        if action == 0 {
            return Ok((dir, at, String::new()));
        }
        if action == 1 {
            let mut out = vec![0; todo.len()];
            let n = efs_protected_tail(&todo, &mut out).unwrap();
            if n == u32::MAX {
                return Err(io::Error::from_raw_os_error(libc::ELOOP));
            }
            out.truncate(n as usize);
            return Ok((dir, at, String::from_utf8(out).unwrap()));
        }
        let span = efs_reach_next(&todo).unwrap();
        let end = (span >> 32) as usize;
        let part = OsStr::from_bytes(&todo[span as u32 as usize..end]);
        match relative(&dir, part) {
            Ok(child) => {
                dir = child;
                if action == 2 {
                    at.pop();
                } else {
                    at.push(part);
                }
                todo.drain(..end);
            }
            Err(e) => {
                let entry = directory_path(&dir)?.join(part);
                let target = std::fs::read_link(&entry);
                let bytes = target
                    .as_ref()
                    .map_or(&[][..], |p| p.as_os_str().as_bytes());
                let regular =
                    target.is_err() && std::fs::symlink_metadata(&entry).is_ok_and(|m| m.is_file());
                let links = state[0];
                let refuse = if target.is_err() {
                    false
                } else if let Some(paths) = protected {
                    let meta = std::fs::symlink_metadata(&entry)?;
                    paths.iter().any(|p| {
                        let id = std::fs::symlink_metadata(p).ok();
                        efs_replaceable(
                            at.join(part).as_os_str().as_bytes(),
                            p.as_os_str().as_bytes(),
                            id.is_some(),
                            meta.dev(),
                            meta.ino(),
                            id.as_ref().map_or(0, |m| m.dev()),
                            id.as_ref().map_or(0, |m| m.ino()),
                        )
                        .unwrap()
                    })
                } else {
                    owned(&dir, &entry)?
                };
                let step = efs_link_step(
                    &mut state,
                    bytes,
                    &todo[end..],
                    e.raw_os_error() == Some(libc::ENOTDIR),
                    regular,
                    refuse,
                )
                .unwrap();
                match step {
                    1 | 2 => {}
                    3 => return Err(e),
                    4..=6 => {
                        let file = at.join(part);
                        let file = file.to_string_lossy();
                        let line = line.to_string_lossy();
                        let mut dst =
                            vec![0; 256 + request.len() + 12 * file.len() + 12 * line.len()];
                        let n = efs_line_error(
                            step,
                            family,
                            request.as_bytes(),
                            line.as_bytes(),
                            file.as_bytes(),
                            protected.is_some(),
                            &mut dst,
                        )
                        .unwrap();
                        dst.truncate(n as usize);
                        let message = String::from_utf8(dst).unwrap();
                        let kind = if step == 6 {
                            io::ErrorKind::PermissionDenied
                        } else {
                            io::ErrorKind::NotADirectory
                        };
                        return Err(io::Error::new(kind, message));
                    }
                    _ => return Err(io::Error::from_raw_os_error(libc::ELOOP)),
                }
                let mut next = vec![0; bytes.len() + todo.len() - end];
                let n = efs_follow(bytes, &todo[end..], links, &mut next).unwrap();
                if n == u32::MAX {
                    return Err(io::Error::from_raw_os_error(libc::ELOOP));
                }
                if step == 1 {
                    dir = File::open("/")?;
                    at = PathBuf::from("/");
                }
                todo = next;
            }
        }
    }
}
pub(crate) fn native_parent(
    ctx: &FsContext,
    path: &str,
    family: u32,
    create: bool,
) -> Answer<Parent> {
    let n = efs_select(&rows(ctx.grants, false), path.as_bytes(), family).unwrap() as usize;
    if n == 0 {
        return Err(error(if family == 1 { 1 } else { 10 }, ""));
    }
    let (dir, _, tail) =
        reach(Path::new(&path[..n]), &stops(ctx), None, path, family).map_err(|e| {
            // The grant-line diagnostic already contains the path and capability.
            if e.kind() == io::ErrorKind::NotADirectory && e.raw_os_error().is_none() {
                error(4, e.to_string())
            } else {
                FsError::from_io(path, e)
            }
        })?;
    let mut dst = vec![0; tail.len() + path.len() - n + 1];
    let end = efs_below(tail.as_bytes(), &path.as_bytes()[n..], &mut dst).unwrap();
    Ok(walk(
        dir,
        std::str::from_utf8(&dst[..end as usize]).unwrap(),
        0,
        create,
    )?)
}
pub fn open_read(
    g: &GrantSet,
    dirs: Option<&AppDirectories>,
    roots: Option<&FsRoots>,
    p: &str,
) -> Answer<File> {
    let ctx = FsContext {
        directories: dirs,
        roots,
        ..FsContext::new(g)
    };
    let ns = efs_namespace(p.as_bytes()).unwrap();
    if ns == 1 {
        return dirs.ok_or_else(|| path_error(7, p))?.open_file(g, p);
    }
    let native;
    let s = if ns == 0 || ns == 2 {
        native = normalize(p)?;
        native.to_str().unwrap()
    } else {
        p
    };
    let status = efs_open_policy(ns, permissions(g, s), ctx.flags()).unwrap();
    if status != 0 {
        if status == 4 {
            return Err(path_error(status, s));
        }
        return Err(error(status, s));
    }
    let f = parent(&ctx, s, false, 1)?.open()?;
    if efs_step(19, 4, 0, kind(&f.metadata()?)).unwrap() != 26 {
        return Err(path_error(9, p));
    }
    Ok(f)
}

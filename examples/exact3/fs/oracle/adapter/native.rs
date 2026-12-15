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
        let path = match efs_namespace(s.as_bytes()).unwrap() {
            0 => PathBuf::from(s),
            3 => {
                let Some(base) = ctx.roots.and_then(|r| r.home.as_ref()) else {
                    continue;
                };
                base.join(&s[6..])
            }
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
fn owned(dir: &File, entry: &Path) -> Answer<bool> {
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
) -> Answer<(File, PathBuf, String)> {
    let mut dir = File::open("/")?;
    let mut at = PathBuf::from("/");
    let mut todo = line.as_os_str().as_bytes().to_vec();
    let mut links = 0;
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
                return Err(io::Error::from_raw_os_error(libc::ELOOP).into());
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
                let entry = PathBuf::from(format!("/proc/self/fd/{}", dir.as_raw_fd())).join(part);
                let target = match std::fs::read_link(&entry) {
                    Ok(target) => target,
                    Err(_)
                        if e.raw_os_error() == Some(libc::ENOTDIR)
                            && efs_reach_next(&todo[end..]).unwrap() == 0
                            && std::fs::symlink_metadata(&entry).is_ok_and(|m| m.is_file()) =>
                    {
                        return Err(error(4, "grant names a file"))
                    }
                    Err(_) => return Err(e.into()),
                };
                let refuse = if let Some(paths) = protected {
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
                if refuse {
                    return Err(error(4, "refused link to grant line"));
                }
                let bytes = target.as_os_str().as_bytes();
                let mut next = vec![0; bytes.len() + todo.len() - end];
                let n = efs_follow(bytes, &todo[end..], links, &mut next).unwrap();
                if n == u32::MAX {
                    return Err(io::Error::from_raw_os_error(libc::ELOOP).into());
                }
                links += 1;
                if target.is_absolute() {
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
    let (dir, _, tail) = reach(Path::new(&path[..n]), &stops(ctx), None)?;
    let relative = format!("{tail}/{}", &path[n..]);
    Ok(walk(dir, &relative, 0, create)?)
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
    let native;
    let s = if ns == 0 || ns == 2 {
        native = normalize(p)?;
        native.to_str().unwrap()
    } else {
        p
    };
    let status = efs_open_policy(ns, permissions(g, s), ctx.flags()).unwrap();
    if status != 0 {
        return Err(error(status, s));
    }
    let f = parent(&ctx, s, false, 1)?.open()?;
    if efs_step(19, 4, 0, kind(&f.metadata()?)).unwrap() != 26 {
        return Err(error(9, "not a regular file"));
    }
    Ok(f)
}

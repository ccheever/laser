use ses_bindings as k;
use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

fn bytes(p: &Path) -> &[u8] {
    p.as_os_str().as_bytes()
}

fn path(mut buf: Vec<u8>, n: i64) -> PathBuf {
    buf.truncate(n.try_into().unwrap());
    OsString::from_vec(buf).into()
}

fn done<T>(q: &mut k::SesRequest, result: &io::Result<T>, absolute: &Path) -> u32 {
    let c = k::SesCompletion {
        session: q.session,
        epoch: q.epoch,
        serial: q.serial,
        resource: q.resource,
        status: match result.as_ref().err().map(io::Error::kind) {
            None => 0,
            Some(io::ErrorKind::NotFound) => 1,
            Some(io::ErrorKind::AlreadyExists) => 2,
            _ => 3,
        },
        count: if result.is_ok() { q.capacity } else { 0 },
        payload: 0,
    };
    k::ses_directory_done(q, &c, bytes(absolute)).unwrap()
}

fn canonical(p: &Path, op: u32) -> io::Result<PathBuf> {
    let mut q = k::ses_directory(1, 1, op).unwrap();
    let result = p.canonicalize();
    match done(&mut q, &result, p) {
        0 | 2 => result,
        1 => Ok(p.to_path_buf()),
        _ => unreachable!(),
    }
}

pub fn socket(dir: &Path) -> PathBuf {
    socket_at(&canonical(dir, 2).unwrap())
}

pub(super) fn socket_at(dir: &Path) -> PathBuf {
    let temp = std::env::temp_dir();
    let mut buf = vec![0; bytes(&temp).len() + 28];
    let n = k::ses_socket(bytes(dir), bytes(&temp), &mut buf).unwrap();
    path(buf, n)
}

pub fn id(app: &Path) -> io::Result<String> {
    let mut buf = vec![0; 8];
    let n = k::ses_id(bytes(&canonical(app, 1)?), &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    Ok(String::from_utf8(buf).unwrap())
}

pub fn default_dir(app: &Path) -> io::Result<PathBuf> {
    let mut buf = vec![0; bytes(app).len() + 16];
    let n = k::ses_default_dir(bytes(app), bytes(&canonical(app, 1)?), &mut buf).unwrap();
    Ok(path(buf, n))
}

pub(super) fn under_session_root(app: &Path, dir: &Path) -> bool {
    let mut buf = vec![0; bytes(app).len() + 7];
    let n = k::ses_root(bytes(app), &mut buf).unwrap();
    let root = path(buf, n);
    let matches = |p: &Path| k::ses_under_root(bytes(p), bytes(dir)).unwrap();
    matches(&root) || canonical(&root, 3).is_ok_and(|p| matches(&p))
}

pub(super) fn ignore_session_root(root: &Path) -> io::Result<()> {
    let mut buf = vec![0; bytes(root).len() + 11];
    let n = k::ses_ignore(bytes(root), &mut buf).unwrap();
    let mut q = k::ses_directory(1, 1, 6).unwrap();
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path(buf, n));
    match done(&mut q, &file, root) {
        5 => return Ok(()),
        2 => return file.map(drop),
        3 => (),
        _ => unreachable!(),
    }
    let mut file = file.unwrap();
    let mut body = [0; 2];
    assert!(k::ses_ignore_body(&mut body).unwrap());
    let result = file.write_all(&body);
    assert_eq!(done(&mut q, &result, root), 3);
    drop(file);
    match done(&mut q, &Ok(()), root) {
        0 => Ok(()),
        2 => result,
        _ => unreachable!(),
    }
}

pub(super) fn canonical_destination(p: &Path) -> io::Result<PathBuf> {
    let mut q = k::ses_directory(1, 1, 4).unwrap();
    let abs = std::path::absolute(p);
    let a = abs.as_deref().unwrap_or(p);
    if done(&mut q, &abs, a) == 2 {
        return abs;
    }
    loop {
        let prefix = q.payload;
        let result = Path::new(OsStr::from_bytes(&bytes(a)[..prefix as usize])).canonicalize();
        match done(&mut q, &result, a) {
            3 => continue,
            2 => return result,
            0 => {
                let base = result.unwrap();
                let mut buf = vec![0; bytes(a).len() + bytes(&base).len() + 1];
                let n = k::ses_destination(bytes(a), prefix, bytes(&base), &mut buf).unwrap();
                return Ok(path(buf, n));
            }
            _ => unreachable!(),
        }
    }
}

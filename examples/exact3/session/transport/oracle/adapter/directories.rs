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

fn completion<T>(q: &k::SesRequest, result: &io::Result<T>) -> k::SesCompletion {
    k::SesCompletion {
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
    }
}

fn done<T>(q: &mut k::SesRequest, result: &io::Result<T>, absolute: &Path) -> u32 {
    let c = completion(q, result);
    // A zero prefix requests the entire OS path when its size exceeds
    // the ABI. Unix rejects that lookup before any parent can resolve.
    let loan = bytes(absolute);
    k::ses_directory_done(
        q,
        &c,
        if loan.len() > u32::MAX as usize {
            &[]
        } else {
            loan
        },
    )
    .unwrap()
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

const PAGE: usize = 65536;

fn buffer(kind: u32, length: usize, resolved: usize) -> Vec<u8> {
    let n = k::ses_directory_bytes(kind, length as u64, resolved as u64).unwrap();
    vec![0; n.try_into().unwrap()]
}

// The adapter loans the output in pages and materializes an OsString.
// The last page always includes the final byte when the name is nonempty.
fn render(input: &Path, kind: u32, finish: impl FnOnce(&[u8], &mut [u8]) -> i64) -> PathBuf {
    let input = bytes(input);
    let mut out = buffer(kind, input.len(), 0);
    let at = input.len().saturating_sub(PAGE);
    for (a, b) in input[..at].chunks(PAGE).zip(out[..at].chunks_mut(PAGE)) {
        assert!(k::ses_directory_page(a, b).unwrap());
    }
    let n = finish(&input[at..], &mut out[at..]);
    assert!(n >= 0);
    path(out, at as i64 + n)
}

pub(super) fn socket_at(dir: &Path) -> PathBuf {
    let mut pages = bytes(dir).chunks(PAGE);
    let mut h = k::ses_socket_feed(true, 0, pages.next().unwrap_or_default()).unwrap();
    for page in pages {
        h = k::ses_socket_feed(false, h, page).unwrap();
    }
    render(&std::env::temp_dir(), 2, |temp, out| {
        k::ses_socket(h, temp, out).unwrap()
    })
}

pub fn id(app: &Path) -> io::Result<String> {
    let mut buf = buffer(1, 0, 0);
    let n = k::ses_id(bytes(&canonical(app, 1)?), &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    Ok(String::from_utf8(buf).unwrap())
}

pub fn default_dir(app: &Path) -> io::Result<PathBuf> {
    let resolved = canonical(app, 1)?;
    Ok(render(app, 9, |part, out| {
        k::ses_default_dir(part, bytes(&resolved), out).unwrap()
    }))
}

fn page(input: &Path, at: u64) -> (&[u8], bool) {
    let rest = &bytes(input)[at as usize..];
    (&rest[..PAGE.min(rest.len())], rest.len() <= PAGE)
}

pub(super) fn under_session_root(app: &Path, dir: &Path) -> bool {
    let mut root: io::Result<_> = Ok(render(app, 3, |part, out| k::ses_root(part, out).unwrap()));
    let mut choice = k::SesRootCheck::default();
    let mut done = k::SesCompletion::default();
    let mut scan = k::SesTransportRoot::default();
    loop {
        let p = root.as_deref().unwrap_or(Path::new(""));
        let (a, end_a) = page(p, scan.left.at);
        let (b, end_b) = page(dir, scan.right.at);
        match k::ses_transport_root_step(&mut scan, &mut choice, &done, a, b, end_a, end_b).unwrap()
        {
            0 | 1 => return choice.contained,
            2 => continue,
            3 if choice.request.op == 3 => {
                root = p.canonicalize();
                done = completion(&choice.request, &root);
            }
            _ => unreachable!(),
        }
    }
}

pub(super) fn ignore_session_root(root: &Path) -> io::Result<()> {
    let name = render(root, 6, |part, out| k::ses_ignore(part, out).unwrap());
    let mut q = k::ses_directory(1, 1, 6).unwrap();
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(name);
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

pub(super) fn absolute(p: &Path) -> io::Result<PathBuf> {
    let raw = bytes(p);
    let mut state = k::ses_absolute_start(&raw[..raw.len().min(PAGE)]).unwrap();
    let current = if state.mode == 1 {
        std::env::current_dir()?
    } else {
        PathBuf::new()
    };
    let mut cwd = bytes(&current);
    let mut output = Vec::new();
    let mut remaining = raw;
    loop {
        let (part, rest) = remaining.split_at(remaining.len().min(PAGE));
        let offset = output.len();
        output.resize(offset + part.len() + cwd.len() + 40, 0);
        let n = k::ses_absolute_page(
            &mut state,
            cwd,
            part,
            rest.is_empty(),
            &mut output[offset..],
        )
        .unwrap();
        output.truncate(offset + usize::try_from(n).unwrap());
        if state.mode == 4 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                String::from_utf8(output).unwrap(),
            ));
        }
        if rest.is_empty() {
            return Ok(OsString::from_vec(output).into());
        }
        remaining = rest;
        cwd = &[];
    }
}

pub(super) fn canonical_destination(p: &Path) -> io::Result<PathBuf> {
    let mut q = k::ses_directory(1, 1, 4).unwrap();
    let abs = absolute(p);
    let a = abs.as_deref().unwrap_or(p);
    if done(&mut q, &abs, a) == 2 {
        return abs;
    }
    loop {
        let prefix = q.payload;
        let p = match prefix {
            0 => a,
            n => Path::new(OsStr::from_bytes(&bytes(a)[..n as usize])),
        };
        let result = p.canonicalize();
        match done(&mut q, &result, a) {
            3 => continue,
            2 => return result,
            0 => {
                let base = result.unwrap();
                let mut buf = buffer(4, bytes(a).len(), bytes(&base).len());
                let n = k::ses_destination(bytes(a), prefix, bytes(&base), &mut buf).unwrap();
                return Ok(path(buf, n));
            }
            _ => unreachable!(),
        }
    }
}

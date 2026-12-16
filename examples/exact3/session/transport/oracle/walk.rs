// Feed the stock ancestor loop and the K ticket protocol the same filesystem.
// The original loop is compiled from directories.rs with only the OS call injected.
use crate::{k, next, path};
use std::io::{self, ErrorKind};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

struct Tree {
    depth: usize,
    root_only: bool,
}

impl Tree {
    fn lookup(&self, p: &Path) -> io::Result<PathBuf> {
        if p.components().any(|c| c.as_os_str() == "E") {
            return Err(ErrorKind::PermissionDenied.into());
        }
        if p.components().count() > self.depth {
            return Err(ErrorKind::NotFound.into());
        }
        Ok(PathBuf::from(if self.root_only { "/" } else { "/a/b/c" }))
    }
}

fn complete(q: &mut k::SesRequest, status: u32, raw: &[u8]) -> u32 {
    let c = k::SesCompletion {
        session: q.session,
        epoch: q.epoch,
        serial: q.serial,
        resource: q.resource,
        status,
        ..Default::default()
    };
    k::ses_directory_done(q, &c, raw).unwrap()
}

fn walk(input: &Path, tree: &Tree) -> io::Result<(PathBuf, usize, usize)> {
    let absolute = crate::adapted::absolute(input)?;
    let raw = absolute.as_os_str().as_bytes();
    let mut q = k::ses_directory(3, 5, 4).unwrap();
    assert_eq!(complete(&mut q, 0, raw), 3, "{input:?}");
    let mut previous = raw.len() + 1;
    loop {
        let n = q.payload as usize;
        assert!(n > 0 && n < previous, "stalled at {n} for {input:?}");
        previous = n;
        let result = tree.lookup(path(&raw[..n]));
        let status = match &result {
            Ok(_) => 0,
            Err(e) if e.kind() == ErrorKind::NotFound => 1,
            Err(_) => 3,
        };
        match complete(&mut q, status, raw) {
            3 => continue,
            2 => return Err(result.unwrap_err()),
            0 => {
                let base = result.unwrap();
                let bytes = base.as_os_str().as_bytes();
                let mut out = vec![0; bytes.len() + raw.len() + 1];
                let end = k::ses_destination(raw, n as u32, bytes, &mut out).unwrap();
                assert!(end >= 0, "{input:?} prefix {n} result {end}");
                return Ok((path(&out[..end as usize]).to_owned(), n, raw.len()));
            }
            code => panic!("unexpected {code} at {input:?} prefix {n}"),
        }
    }
}

#[derive(Default)]
pub struct Cases {
    seed: u64,
    pub partial: usize,
    pub full: usize,
    pub root: usize,
    pub denied: usize,
    pub missing: usize,
}

impl Cases {
    pub fn check(&mut self, index: usize) {
        const PARTS: &[&[u8]] = &[
            b".", b"..", b"a", b"bc", b"/", b"//", b"E", b".x", b"..x", b"\xff", b"",
        ];
        let mut bytes = if next(&mut self.seed) % 2 == 0 {
            b"/".to_vec()
        } else {
            b"//".to_vec()
        };
        for _ in 0..next(&mut self.seed) % 12 {
            bytes.extend(PARTS[next(&mut self.seed) % PARTS.len()]);
            if next(&mut self.seed) % 2 == 0 {
                bytes.push(b'/');
            }
        }
        let tree = Tree {
            depth: next(&mut self.seed) % 6,
            root_only: next(&mut self.seed) % 2 == 0,
        };
        let input = path(&bytes);
        let expected = exact_session::walk(input, |p| tree.lookup(p));
        let got = walk(input, &tree)
            .map(|(p, n, len)| {
                if n == 1 {
                    self.root += 1;
                } else if n == len {
                    self.full += 1;
                } else {
                    self.partial += 1;
                }
                p
            })
            .map_err(|e| {
                match e.kind() {
                    ErrorKind::PermissionDenied => self.denied += 1,
                    ErrorKind::NotFound => self.missing += 1,
                    _ => panic!("unexpected {e} on {input:?}"),
                }
                e
            });
        let value = |r: io::Result<PathBuf>| {
            r.map(PathBuf::into_os_string)
                .map_err(|e| (e.kind(), e.to_string(), e.raw_os_error()))
        };
        assert_eq!(
            value(got),
            value(expected),
            "case {index} {input:?} depth {} root {}",
            tree.depth,
            tree.root_only
        );
    }
}

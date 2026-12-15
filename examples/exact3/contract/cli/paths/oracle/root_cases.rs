use std::cell::RefCell;
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

#[allow(dead_code)]
mod reference;

#[derive(Default, Debug)]
struct Case {
    named: Option<OsString>,
    manifest: Option<OsString>,
    exe: Option<PathBuf>,
    canon_error: bool,
    hit: usize,
}

#[derive(Default, Debug, PartialEq)]
struct Trace {
    requests: Vec<(u32, Vec<u8>)>,
    result: ResultBytes,
}
#[derive(Default, Debug, PartialEq)]
struct ResultBytes(bool, Vec<u8>);

mod host {
    use super::*;
    use std::io;

    thread_local! {
        static STATE:RefCell<(Case,Trace)> = RefCell::default();
    }
    pub fn run(case: Case) -> (Case, Trace) {
        STATE.replace((case, Trace::default()));
        if let Err(message) = reference::find_for_executable() {
            STATE.with_borrow_mut(|(_, t)| t.result = ResultBytes(false, message.into_bytes()));
        }
        STATE.take()
    }
    pub fn var_os(name: &str) -> Option<OsString> {
        STATE.with_borrow_mut(|(c, t)| match name {
            "EXACT_ROOT" => {
                t.requests.push((1, vec![]));
                c.named.clone()
            }
            "CARGO_MANIFEST_DIR" => {
                t.requests.push((4, vec![]));
                c.manifest.clone()
            }
            _ => panic!(),
        })
    }
    pub fn current_exe() -> io::Result<PathBuf> {
        STATE.with_borrow_mut(|(c, t)| {
            t.requests.push((5, vec![]));
            c.exe.clone().ok_or(io::ErrorKind::NotFound.into())
        })
    }
    pub fn canonicalize(p: PathBuf) -> io::Result<PathBuf> {
        STATE.with_borrow_mut(|(c, t)| {
            t.requests.push((6, vec![]));
            if c.canon_error {
                Err(io::ErrorKind::NotFound.into())
            } else {
                Ok(p)
            }
        })
    }
    pub fn probe(file: PathBuf) -> bool {
        STATE.with_borrow_mut(|(c, t)| {
            t.requests.push((3, file.into_os_string().into_vec()));
            c.hit == t.requests.iter().filter(|x| x.0 == 3).count()
        })
    }
    pub fn publish(path: PathBuf) {
        STATE.with_borrow_mut(|(_, t)| {
            t.result = ResultBytes(true, path.into_os_string().into_vec())
        });
    }
}

fn fixed() -> Vec<Case> {
    let mut cases = Vec::new();
    for raw in [
        &b"/checkout"[..],
        b"",
        b"//a//b/./",
        b"/\xff/\xe2\x82",
        b"///./",
        b"/../x/.",
    ] {
        for hit in 0..=1 {
            cases.push(Case {
                named: Some(OsStr::from_bytes(raw).into()),
                manifest: Some("/ignored".into()),
                hit,
                ..Case::default()
            });
        }
    }
    for (manifest, exe) in [
        (None, Some("/checkout/target/debug/contract")),
        (Some("/else//./cli/"), Some("/checkout/bin/contract")),
        (Some("./relative/.././"), None),
        (Some(""), None),
        (None, None),
        (Some("/"), Some("/")),
        (Some("//a/.././/x"), Some("/a/b")),
    ] {
        for hit in 0..=6 {
            cases.push(Case {
                manifest: manifest.map(Into::into),
                exe: exe.map(Into::into),
                hit,
                ..Case::default()
            });
        }
    }
    cases.push(Case {
        exe: Some("/outside/bin".into()),
        canon_error: true,
        ..Case::default()
    });
    cases
}
#[cfg(not(sweep))]
fn main() {
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    fn opt(raw: Option<&OsStr>) -> String {
        raw.map(|s| hex(s.as_bytes())).unwrap_or("-".to_owned())
    }
    for c in fixed() {
        let (c, t) = host::run(c);
        let mut fields = vec![
            opt(c.named.as_deref()),
            opt(c.manifest.as_deref()),
            opt(c.exe.as_deref().map(Path::as_os_str)),
            u8::from(c.canon_error).to_string(),
            c.hit.to_string(),
            u8::from(t.result.0).to_string(),
            hex(&t.result.1),
        ];
        for (code, body) in t.requests {
            fields.push(format!("{code}:{}", hex(&body)));
        }
        println!("{}", fields.join("\t"));
    }
}

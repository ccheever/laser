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
    pub fn run(case: Case, find: fn() -> Result<(), String>) -> (Case, Trace) {
        STATE.replace((case, Trace::default()));
        if let Err(message) = find() {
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
    let mut cases = include!("sdk_inputs.rs");
    for raw in [
        &b"/checkout"[..],
        b"",
        b"//a//b/./",
        b"/\xff/\xe2\x82",
        b"///./",
        b"/../x/.",
        b"/\xc3\xa9/x",
        b"/\xf0\x9f\x99\x82\xffx",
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
        let (c, t) = host::run(c, reference::find_for_executable);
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

#[cfg(sweep)]
extern crate self as cli_k;
#[cfg(sweep)]
#[path = "abi/root.rs"]
mod bindings;
#[cfg(sweep)]
use bindings::{cli_find_for_executable, cli_sdk_root};
#[cfg(sweep)]
mod fault;
#[cfg(sweep)]
mod real;
#[cfg(sweep)]
#[allow(dead_code)]
mod sim;
#[cfg(sweep)]
fn skip(name: &str) -> bool {
    std::env::args().nth(1).as_deref() == Some(name)
}

#[cfg(sweep)]
fn main() {
    if std::env::args().len() > 1 {
        // Fresh process, no root published. The check supplies an invalid
        // EXACT_ROOT, then a real checkout and a second successful set.
        let a = real::sdk_root();
        let b = fault::sdk_root();
        let want = contract::root::find_for_executable();
        assert!(want.is_err());
        assert_eq!(a, Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")));
        assert_eq!(real::find_for_executable(), want);
        for (entry, ok) in [
            ("sdk_root", a == b),
            ("find_for_executable", fault::find_for_executable() == want),
        ] {
            if !ok && skip(entry) {
                println!("mismatch {entry}");
                std::process::exit(7);
            }
            assert!(ok);
        }
        // Single-threaded oracle only. No library or adapter mutates env.
        for value in [
            env!("CARGO_MANIFEST_DIR").to_owned() + "/../..",
            std::env::var("RUST_TREE").unwrap(),
        ] {
            unsafe {
                std::env::set_var("EXACT_ROOT", value);
            }
            assert_eq!(contract::root::find_for_executable(), Ok(()));
            assert_eq!(real::find_for_executable(), Ok(()));
            assert_eq!(
                contract::root::sdk_root().as_os_str(),
                real::sdk_root().as_os_str()
            );
        }
        return;
    }
    let mut seed = 0x519c8e32u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let mut checked = 0;
    let mut refused = 0;
    for i in 0..1_000_000 {
        let mut path = Vec::new();
        let parts: &[&[u8]] = &[
            b"/",
            b"//",
            b".",
            b"./",
            b"../",
            b"a",
            b"/x/",
            b"\xe2\x82",
            b"\0",
            b"\n",
            b"\xff",
            b".hidden",
            b".//..",
            b"/./",
            b"x.contract",
        ];
        for _ in 0..next(20) {
            path.extend_from_slice(parts[next(parts.len())]);
        }
        if i % 4 == 0 {
            path.push((i / 4) as u8);
        }
        if i % 8192 == 0 {
            path.extend(std::iter::repeat_n(b'a', 4096));
        }
        let mut case = Case {
            hit: next(8),
            canon_error: next(9) == 0,
            ..Case::default()
        };
        match next(5) {
            0 | 1 => case.named = Some(OsString::from_vec(path)),
            2 => case.exe = Some(OsString::from_vec(path).into()),
            _ => {
                case.manifest = Some(OsString::from_vec(path));
                if next(2) != 0 {
                    case.exe = Some("/checkout/bin/contract".into());
                }
            }
        }
        let (c, want) = host::run(case, reference::find_for_executable);
        let (c, got) = host::run(c, sim::find_for_executable);
        assert_eq!(got, want, "case {i} {c:?}");
        if !got.result.0 {
            refused += 1;
        }
        checked += 1;
    }
    println!("seed 519c8e32 root {checked} refused {refused}");
}

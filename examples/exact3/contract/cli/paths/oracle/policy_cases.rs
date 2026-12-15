// Public behavior comes from contract::WorkspacePolicy. The two private
// readers run as pinned Rust functions in policy_reference and resolve_ref.
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
mod policy_reference;
mod resolve_ref;
mod sources;

#[cfg(not(sweep))]
fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_owned();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(not(sweep))]
fn main() {
    for root in ["/", "/work", "/dir/nested", "/β"] {
        let p = policy_reference::fixture(root);
        for raw in [
            "",
            "a",
            "a/b",
            "a/..",
            "..",
            "../x",
            "a/./..",
            "a/./b",
            "/work",
            "/work/",
            "/work/./a",
            "/work/../x",
            "/work2/x",
            "/work//usr",
            "/dir/./nested/abc",
            "/dir/nested/../a",
            ".",
            "./",
            "./a///b/",
            "a\\b",
            "/work/a\\b",
            "/β/東",
            "\0",
            "/x\0",
            "/",
            "\x01",
            "/work///work/f /work\\k /work /works",
            "/dir/nested\\/dir/nested/tmp",
            "/β/β/β/β",
            "////./x/",
        ] {
            let parsed = policy_reference::parse(&p, raw);
            let scrub = p.scrub_message(raw);
            let (ok, s) = match parsed {
                Ok(x) => (1, x),
                Err(e) => (0, e.to_string()),
            };
            // A canonicalization lookup outside root is a separate host
            // request. Record lexical inputs when no lookup is necessary.
            let outside = raw.starts_with('/') && !Path::new(raw).starts_with(root);
            let norm = if outside {
                None
            } else {
                p.normalize_path_str(raw)
            };
            let status = if outside { 2 } else { u8::from(norm.is_some()) };
            println!(
                "policy\t{}\t{}\t{ok}\t{}\t{status}\t{}\t{}",
                hex(root.as_bytes()),
                hex(raw.as_bytes()),
                hex(s.as_bytes()),
                hex(norm.unwrap_or_default().as_bytes()),
                hex(scrub.as_bytes())
            );
        }
    }
    for raw in [
        &b""[..],
        b"/",
        b"//a",
        b"../a/../",
        b"../..",
        b"/..",
        b"/./../..",
        b"a/../../b",
        b"a//b/../..",
        b"/.//x/../a/\xff",
        b"./.hidden/file.contract",
        b"\x00/../a/",
    ] {
        let result = resolve_ref::lexical(Path::new(OsStr::from_bytes(raw)));
        println!(
            "lexical\t{}\t{}",
            hex(raw),
            hex(result.as_os_str().as_bytes())
        );
    }
}

#[cfg(sweep)]
#[path = "abi/workspace_policy.rs"]
mod bindings;

#[cfg(sweep)]
fn main() {
    use bindings::*;
    if std::env::args().nth(1).is_some() {
        let path = Path::new("x/../y");
        if lexical_fault::lexical(path) != resolve_ref::lexical(path) {
            println!("mismatch lexical");
            std::process::exit(7)
        }
        return;
    }
    let mut seed = 0xa723f544u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let mut total = 0;
    let mut errors = 0;
    let mut invalid = 0;
    let mut outside = 0;
    let mut tmp = Vec::new();
    let mut dst = Vec::new();
    let components = [
        "",
        ".",
        "..",
        ".x",
        "./",
        "/",
        "//",
        "../",
        "/./",
        "/../",
        "a",
        "a/b",
        "a/../",
        "\0",
        "\n",
        "\\",
        "β",
        "🙂",
        "/work",
        "/dir/nested",
        ".contract",
        ".git",
        "target",
    ];
    for i in 0..1_000_000 {
        let root = ["/", "/work", "/β", "/dir/nested"][next(4)];
        let policy = policy_reference::fixture(root);
        let mut raw = String::new();
        if next(4) == 0 {
            raw += root;
            raw += "/";
        }
        for _ in 0..next(16) {
            raw += components[next(components.len())];
        }
        if i % 1024 == 0 {
            raw += &"a".repeat([254, 255, 256, 4095, 4096, 4097][next(6)]);
        }
        let mut bytes = raw.as_bytes().to_vec();
        bytes.insert(next(bytes.len() + 1), i as u8);
        dst.resize(bytes.len().max(80), 0);
        tmp.resize(bytes.len(), 0);
        let expected = resolve_ref::lexical(Path::new(OsStr::from_bytes(&bytes)));
        assert_eq!(
            lexical::lexical(Path::new(OsStr::from_bytes(&bytes))).as_os_str(),
            expected.as_os_str(),
            "adapter {i} {bytes:?}"
        );
        let n = cli_lexical(&bytes, &mut dst[..bytes.len()]).unwrap();
        assert_eq!(
            n,
            expected.as_os_str().len() as i64,
            "lexical {i} {bytes:?}"
        );
        assert_eq!(
            &dst[..n as usize],
            expected.as_os_str().as_bytes(),
            "lexical {i} {bytes:?}"
        );
        let parsed = policy_reference::parse(&policy, &raw);
        let n = cli_policy_path(0, root.as_bytes(), raw.as_bytes(), &mut dst).unwrap();
        match parsed {
            Ok(want) => {
                assert_eq!(n, want.len() as i64, "parse {i} {root} {raw:?}");
                assert_eq!(
                    &dst[..n as usize],
                    want.as_bytes(),
                    "parse {i} {root} {raw:?}"
                );
            }
            Err(e) => {
                errors += 1;
                let want = e.to_string();
                assert_eq!(n, -10 - want.len() as i64, "refuse {i} {root} {raw:?}");
                assert_eq!(
                    &dst[..want.len()],
                    want.as_bytes(),
                    "refuse {i} {root} {raw:?}"
                );
            }
        }
        let n = cli_policy_path(1, root.as_bytes(), raw.as_bytes(), &mut dst).unwrap();
        if raw.starts_with('/') && !Path::new(&raw).starts_with(root) {
            outside += 1;
            assert_eq!(n, -3, "request {i} {root} {raw:?}");
        } else {
            let want = policy.normalize_path_str(&raw);
            assert_eq!(
                n,
                want.as_ref().map_or(-4, |s| s.len() as i64),
                "normalize {i} {root} {raw:?}"
            );
            if let Some(want) = want {
                assert_eq!(
                    &dst[..n as usize],
                    want.as_bytes(),
                    "normalize {i} {root} {raw:?}"
                );
            }
        }
        let want = policy.scrub_message(&raw);
        let n = cli_workspace_policy_scrub_message(
            root.as_bytes(),
            raw.as_bytes(),
            &mut tmp[..raw.len()],
            &mut dst[..raw.len()],
        )
        .unwrap();
        assert_eq!(n, want.len() as i64, "scrub {i} {root} {raw:?}");
        assert_eq!(
            &dst[..n as usize],
            want.as_bytes(),
            "scrub {i} {root} {raw:?}"
        );
        if std::str::from_utf8(&bytes).is_err() {
            invalid += 1;
            assert_eq!(
                cli_policy_path(0, root.as_bytes(), &bytes, &mut dst).unwrap(),
                -2,
                "{i} {bytes:?}"
            );
            assert_eq!(
                cli_workspace_policy_scrub_message(root.as_bytes(), &bytes, &mut tmp, &mut dst)
                    .unwrap(),
                -2,
                "{i} {bytes:?}"
            );
        }
        total += 1;
    }
    println!(
        "seed a723f544 policy {total} errors {errors} canonicalize {outside} invalid {invalid}"
    );
}

#[cfg(sweep)]
extern crate self as cli_k;
#[cfg(sweep)]
use bindings::cli_lexical;
#[cfg(sweep)]
mod lexical;
#[cfg(sweep)]
mod lexical_fault;
#[cfg(sweep)]
fn skip(name: &str) -> bool {
    std::env::args().nth(1).as_deref() == Some(name)
}

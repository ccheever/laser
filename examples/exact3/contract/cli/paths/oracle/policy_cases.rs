// Public behavior comes from contract::WorkspacePolicy. The two private
// readers run as pinned Rust functions in policy_reference and resolve_ref.
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
mod policy_reference;
mod resolve_ref;
mod sources;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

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
            let norm = if outside {None} else {p.normalize_path_str(raw)};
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

// Exercise the same Unix Path operations as artifact(), root() and
// swift_module_cache(). Avoid a million file reads or environment edits.
fn path_generated() -> usize {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};
    let mut state = 0x73bda204u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as usize
    };
    let parts: &[&[u8]] = &[
        b"",
        b"/",
        b"//",
        b"./",
        b"/./",
        b"../",
        b".",
        b"..",
        b".hidden",
        b"a",
        b"/b/",
        b"ab",
        b"a/",
        b"/a",
        b"\xff",
        b"\xc3\xa9",
        b"\0",
        b"\\",
        b"././",
    ];
    let mut raw = Vec::new();
    let mut root = Vec::new();
    let mut dst = [0; 512];
    let mut size = [0; 1];
    let mut hash = [0; 71];
    let mut count = 0;
    for i in 0..1_000_000 {
        raw.clear();
        root.clear();
        for _ in 0..next() % 10 {
            root.extend_from_slice(parts[next() % parts.len()]);
        }
        match i % 4 {
            0 => raw.extend_from_slice(&root),
            1 => {
                raw.extend_from_slice(&root);
                raw.push(b'/');
            }
            2 => {
                for &b in &root {
                    raw.push(b);
                    if b == b'/' {
                        raw.extend_from_slice(b"./");
                    }
                }
            }
            _ => {}
        }
        for _ in 0..next() % 10 {
            raw.extend_from_slice(parts[next() % parts.len()]);
        }
        if i % 7 == 0 {
            raw.push(i as u8);
        }
        let p = Path::new(OsStr::from_bytes(&raw));
        let r = Path::new(OsStr::from_bytes(&root));
        let expected = p.strip_prefix(r).unwrap_or(p).display().to_string();
        let n = ffi::at_artifact(&root, &raw, b"", &mut [0; 10], &mut dst, &mut hash, &mut size).unwrap();
        assert_eq!(
            dst.get(..n as usize),
            Some(expected.as_bytes()),
            "artifact {i} {root:?} {raw:?}"
        );
        let n = ffi::at_root(&raw, &mut dst).unwrap();
        assert_eq!(
            dst.get(..n as usize),
            Some(p.join("../..").as_os_str().as_bytes()),
            "root {i} {raw:?}"
        );
        let present = i % 2 == 0;
        let expected = if present {
            r.to_path_buf()
        } else {
            p.join("swift-cache")
        };
        let n = ffi::at_swift_module_cache(&raw, &root, present, &mut dst).unwrap();
        assert_eq!(
            dst.get(..n as usize),
            Some(expected.as_os_str().as_bytes()),
            "cache {i} {root:?} {raw:?}"
        );
        count += 1;
    }
    count
}

use std::{
    ffi::OsStr,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};
#[cfg(sweep)]
#[path = "abi/missing.rs"]
mod missing;
mod missing_reference;

fn path(s: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(s))
}
fn raw(p: &Path) -> &[u8] {
    p.as_os_str().as_bytes()
}

#[cfg(not(sweep))]
fn main() {
    fn hex(s: &[u8]) -> String {
        if s.is_empty() {
            return "-".into();
        }
        s.iter().map(|b| format!("{b:02x}")).collect()
    }
    for p in [
        b"".as_slice(),
        b".",
        b"..",
        b"/",
        b"/.",
        b"///",
        b"././",
        b"a",
        b"./a",
        b"../a/",
        b"/a",
        b"b/./a",
        b"b///a//.",
        b"../a/..",
        b"/x/../.a",
        b"./a/..x",
        b"e/x.",
        b".x",
        b"x",
        b"abc",
        b"x..",
        b"a/\xff.contract",
    ] {
        for mode in 0..5 {
            for reply in [b"/abc".as_slice(), b"/", b""] {
                let mut seen = PathBuf::new();
                let key =
                    missing_reference::missing_file_key(path(p), mode, path(reply), &mut seen);
                println!(
                    "{}\t{mode}\t{}\t{}\t{}",
                    hex(p),
                    hex(reply),
                    hex(raw(&seen)),
                    hex(key.as_deref().map(raw).unwrap_or_default())
                );
            }
        }
    }
}

#[cfg(sweep)]
fn main() {
    let mut seed = 0x51983c11u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let names = [
        b"".as_slice(),
        b"/",
        b".",
        b"./",
        b"//",
        b"/./",
        b"..",
        b"...",
        b".x",
        b".contract",
        b"file.contract",
        b"/\xff",
        b"\x00",
        b"\r\n",
        b"\xc3\xa9",
    ];
    let mut total = 0;
    let mut absent = 0;
    let mut invalid = 0;
    for i in 0..1_000_000 {
        let mut p = Vec::new();
        for _ in 0..next(18) {
            if next(2) == 0 {
                p.push(b'/');
            }
            p.extend_from_slice(names[next(names.len())]);
        }
        if i % 100_000 == 0 {
            p.extend(std::iter::repeat_n(b'/', 4096));
        }
        let mode = next(5) as u32;
        let reply = [b"/".as_slice(), b"/can", b"/\xfe"][next(3)];
        let mut seen = PathBuf::new();
        let want = missing_reference::missing_file_key(path(&p), mode, path(reply), &mut seen);
        let mut dst = vec![0; p.len() + reply.len() + 1];
        let mut state = [0; 2];
        let mut yes = false;
        let mut parent = b"".as_slice();
        let mut observed = PathBuf::new();
        let mut got = None;
        for _ in 0..4 {
            let code = missing::cli_missing(&p, parent, yes, &mut state, &mut dst).unwrap();
            let ask = &dst[..state[1] as usize];
            match code {
                0 => break,
                1 => {
                    assert_eq!(ask, p);
                    yes = mode >= 2;
                }
                2 => {
                    observed = path(ask).to_owned();
                    yes = mode >= 3;
                    parent = reply;
                }
                3 => {
                    assert_eq!(ask, reply);
                    yes = mode == 4;
                }
                4 => {
                    got = Some(path(ask).to_owned());
                    break;
                }
                _ => panic!("{i} {p:?} {code}"),
            }
        }
        assert_eq!(raw(&seen), raw(&observed), "parent {i} {p:?}");
        assert_eq!(
            want.as_deref().map(raw),
            got.as_deref().map(raw),
            "key {i} {p:?}"
        );
        absent += usize::from(want.is_none());
        invalid += usize::from(std::str::from_utf8(&p).is_err());
        total += 1;
    }
    println!("seed 51983c11 missing {total} absent {absent} invalid {invalid}");
}

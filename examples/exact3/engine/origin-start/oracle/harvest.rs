use exact_origin_start::{account_directory, Why};
use std::{fmt::Write, os::unix::ffi::OsStrExt, path::Path};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut s, b| {
        write!(s, "{b:02x}").unwrap();
        s
    })
}

#[test]
fn harvest() {
    let mut rows = String::new();
    let mut path = |base: &str, key: &str| {
        let result = match account_directory(Path::new(base), key) {
            Ok(p) => hex(p.as_os_str().as_bytes()),
            Err(e) => match e.why {
                Why::Relative => "relative".into(),
                Why::AccountKey => "key".into(),
                _ => panic!("{e}"),
            },
        };
        writeln!(
            rows,
            "path\t{}\t{}\t{result}",
            hex(base.as_bytes()),
            hex(key.as_bytes())
        )
        .unwrap();
    };
    let first = include_str!("start/accounts.rs")
        .lines()
        .find(|l| l.starts_with("const FIRST_KEY"))
        .unwrap()
        .split('"')
        .nth(1)
        .unwrap();
    for key in [
        first,
        "../escape",
        "",
        &first[..63],
        &first.to_uppercase(),
        &format!("{}../", &first[..61]),
        &"b".repeat(65),
    ] {
        path("/data", key);
    }
    for base in ["relative", "", "/", "/data/", "/données//", "/data/."] {
        path(base, first);
    }
    path("relative", "bad");
    let mut seed = 0x91b43u32;
    for byte in b"/09:`afg"
        .iter()
        .copied()
        .filter(u8::is_ascii)
        .chain(0..24)
    {
        let mut key = *first.as_bytes().first_chunk::<64>().unwrap();
        for c in &mut key {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *c = b"0123456789abcdef"[(seed >> 28) as usize];
        }
        if byte >= 32 {
            key[63] = byte;
        }
        path("/base", std::str::from_utf8(&key).unwrap());
    }
    for byte in ['G', 'a', '0', 'f', '/', ':', '`', 'g'] {
        path("/x", &format!("{byte}{}", "a".repeat(63)));
    }
    std::fs::write(std::env::var_os("OST_ROWS").unwrap(), rows).unwrap();
}

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
include!("abi/link.rs");
mod stock {
    include!("stock.rs");
}

fn pack(rows: &[&[u8]]) -> (Vec<u32>, Vec<u8>) {
    (rows.iter().map(|x| x.len() as u32).collect(), rows.concat())
}

fn path_case(x: u32, i: u32) {
    let suffixes: &[&[u8]] = &[
        b"",
        b".swift",
        b"/.swift",
        b".a",
        b"/.a",
        b"//.",
        b"/../",
        b".a/.",
        b"/TransportHost.swift",
        b"/apple/./swift//IbexCarrier.swift/.",
        b".swift.old",
        b".swift/",
        b"/.b.swift",
        b"apple/swift/IbexCarrier.swift",
        b"/swift/IbexCarrier.swift",
        b"/.//.",
    ];
    let mut raw = x.to_le_bytes().to_vec();
    raw.push(i as u8);
    if i % 33 == 0 {
        raw.clear();
    }
    if i % 131071 == 0 {
        raw.resize(65535, b'/');
    }
    raw.extend_from_slice(suffixes[(x >> 28) as usize]);
    let paths: &[&[u8]] = &[
        b"lib.a",
        &raw,
        b"a.swift",
        b"test.so",
        b"apple/swift/IbexCarrier.swift",
        b"TransportHost.swift/.",
    ];
    let paths = &paths[..(x as usize >> 19) % 7];
    let (lens, data) = pack(paths);
    let mode = i % 4;
    let mut ids = [u32::MAX; 6];
    let mut counts = [0; 3];
    let list: Vec<_> = paths
        .iter()
        .map(|p| Path::new(OsStr::from_bytes(p)))
        .collect();
    let (want, split, has) = stock::source(&list, mode);
    assert!(
        at_link_sources(mode, &lens, &data, &mut ids, &mut counts).unwrap(),
        "{i} {mode} {list:?}"
    );
    assert_eq!(
        counts,
        [split as u32, want.len() as u32, has as u32],
        "{i} {mode} {list:?}"
    );
    assert_eq!(&ids[..want.len()], want.as_slice(), "{i} {mode} {list:?}");
}

fn plist_case(x: u32, i: u32) {
    let names = [
        "", "x", "a", "a\0", "b", "é", "路", "😀", "a/b", "a\nb", "e\u{301}", "lock", "lock:",
        "Aa", "BB",
    ];
    let mut keys: Vec<&str> = (0..i % 11)
        .map(|j| names[(x.rotate_left(3 * j) as usize) % names.len()])
        .collect();
    let mut split = x as usize % (keys.len() + 1);
    let mut ids = [0u32; 12];
    let usage = i & 1 == 1;
    let want = if usage {
        let mut second = keys.split_off(split);
        keys.sort();
        keys.dedup();
        second.sort();
        second.dedup();
        split = keys.len();
        keys.extend(second);
        let mut m: BTreeMap<_, _> = keys[..split].iter().zip(0u32..).collect();
        m.extend(keys[split..].iter().zip(split as u32..));
        m.into_values().collect::<Vec<_>>()
    } else {
        let mut order = (0..split as u32).collect::<Vec<_>>();
        let mut values = keys[..split].to_vec();
        for (j, k) in keys[split..].iter().enumerate() {
            if !values.contains(k) {
                values.push(k);
                order.push((j + split) as u32);
            }
        }
        order
    };
    let (lens, data) = pack(&keys.iter().map(|k| k.as_bytes()).collect::<Vec<_>>());
    let n = at_link_plist(usage, split as u32, &lens, &data, &mut ids).unwrap();
    assert_eq!(n, want.len() as i64, "{i} {keys:?} {split}");
    assert_eq!(&ids[..want.len()], want.as_slice(), "{i} {keys:?} {split}");
}

fn command_case(x: u32, i: u32) {
    let mut slots = [0; 256];
    let mut dst = [0; 512];
    let tape=b"--sdk\0@sdk_name\0swiftc\0-sdk\0@sdk\0-target\0@triple\0@out:Bridge.h\0@root:apple/include\0@separate\0@output\0@link_paths\0@compile_args\0@include:apple/development/Host.h\0";
    let root = [
        "",
        "a/",
        "/root",
        "/a=b 🐦",
        "trailing//",
        "a\n",
        "@xi",
        "main\0here",
    ][(x >> 29) as usize];
    let output = format!("{root}{x}");
    let sdk = format!("{output}.sdk");
    let n = at_link_arguments(
        tape,
        root.as_bytes(),
        output.as_bytes(),
        b"ios",
        sdk.as_bytes(),
        b"arm64",
        &mut slots,
        &mut dst,
    )
    .unwrap();
    assert!(n > 0, "{i} {root:?}");
    let mut start = 0;
    let mut got = vec![];
    for op in tape.split(|b| *b == 0).filter(|s| !s.is_empty()) {
        let span = slots[start + 1];
        let data = &dst[(span >> 32) as usize..span as u32 as usize];
        got.push((slots[start], std::str::from_utf8(data).unwrap()));
        start += op.len() + 1;
    }
    let bridge = Path::new(&output).join("Bridge.h");
    let include = Path::new(root).join("apple/include");
    let header = format!(
        "#include \"{}\"\n",
        Path::new(root).join("apple/development/Host.h").display()
    );
    assert_eq!(
        got,
        [
            (1, "--sdk"),
            (1, "ios"),
            (1, "swiftc"),
            (1, "-sdk"),
            (1, &*sdk),
            (1, "-target"),
            (1, "arm64"),
            (1, bridge.to_str().unwrap()),
            (1, include.to_str().unwrap()),
            (0, ""),
            (2, &output),
            (5, ""),
            (0, ""),
            (3, &header)
        ],
        "{i}"
    );
}

fn main() {
    let count: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut x = 0xc78df81cu32;
    let mut counts = [0u32; 4];
    for i in 0..count {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        path_case(x, i);
        counts[0] += 1;
        plist_case(x, i);
        counts[1] += 1;
        command_case(x, i);
        counts[2] += 1;
        let words = stock::WORDS;
        let symbols = format!(
            "{}{}{}{}",
            words[x as usize % words.len()],
            (i % 128) as u8 as char,
            words[(x >> 16) as usize % words.len()],
            x
        );
        let enabled = (x >> 1) & 0x1ffff;
        let want = stock::symbols(enabled, &symbols);
        let mut dst = [0; 1024];
        let n = at_link_verify(enabled, symbols.as_bytes(), &mut dst).unwrap();
        assert_eq!(n, want.len() as i64, "{i} {symbols:?} {enabled}");
        assert_eq!(
            &dst[..n as usize],
            want.as_bytes(),
            "{i} {symbols:?} {enabled}"
        );
        counts[3] += 1;
    }
    println!("{counts:?}");
}

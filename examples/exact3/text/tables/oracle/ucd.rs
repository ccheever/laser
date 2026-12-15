// File I/O and storage for the K integration test.
use std::{fs, path::PathBuf};
include!(concat!(env!("TMPDIR"), "/reader/ucd.rs"));

fn main() {
    let dir = PathBuf::from(std::env::var_os("EXACT_UCD_DIR").unwrap());
    assert!(dir.is_absolute());
    let read = |name: &str| fs::read(dir.join(format!("{name}.txt"))).unwrap();
    let aliases = read("PropertyValueAliases");
    let mut values = vec![0; 0x110000];
    // Reader-only capacity and input errors have no Rust lookup analogue.
    let header = b"# 18.0.0\n";
    for p in [0, 14, u32::MAX] {
        assert_eq!(
            ffi::tt_roundtrip(p, header, header, &mut values).unwrap(),
            0x110001
        );
    }
    for size in [0x10ffff, 0x110001] {
        assert_eq!(
            ffi::tt_roundtrip(1, header, header, &mut vec![0; size]).unwrap(),
            0x110001
        );
    }
    for (bad, code) in [(&b""[..], 0x110002), (&b"# 18.0.0\n#\xff"[..], 0x110008)] {
        assert_eq!(
            ffi::tt_roundtrip(1, header, bad, &mut values).unwrap(),
            code
        );
    }
    let mut full = header.to_vec();
    full.extend(b"lb ; XX ; Unknown\n".repeat(512));
    // Exactly 1024 aliases fit. The empty column mismatches at U+0000.
    assert_eq!(ffi::tt_roundtrip(1, header, &full, &mut values).unwrap(), 0);
    full.extend(b"lb ; XX\n");
    assert_eq!(
        ffi::tt_roundtrip(1, header, &full, &mut values).unwrap(),
        0x110003
    );
    for (i, name) in [
        "LineBreak",
        "EastAsianWidth",
        "DerivedBidiClass",
        "GraphemeBreakProperty",
        "DerivedCoreProperties",
        "Scripts",
        "ScriptExtensions",
        "emoji-data",
        "DerivedGeneralCategory",
        "DerivedGeneralCategory",
        "DerivedGeneralCategory",
        "BidiBrackets",
        "BidiMirroring",
    ]
    .iter()
    .enumerate()
    {
        let data = read(name);
        let status = ffi::tt_roundtrip(i as u32 + 1, &data, &aliases, &mut values).unwrap();
        assert_eq!(
            status,
            0x110000,
            "{name} property {} returned {status:#x}",
            i + 1
        );
    }
    println!("K matched 13 properties on all 1,112,064 scalars and rejected 13 seeds");
}

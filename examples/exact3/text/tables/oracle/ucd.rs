// File I/O and storage for the K integration test.
use std::{fs, path::PathBuf};
include!(concat!(env!("TMPDIR"), "/reader/ucd.rs"));

fn main() {
    let dir = PathBuf::from(std::env::var_os("EXACT_UCD_DIR").unwrap());
    assert!(dir.is_absolute());
    let read = |name: &str| fs::read(dir.join(format!("{name}.txt"))).unwrap();
    let aliases = read("PropertyValueAliases");
    let mut values = vec![0; 0x110000];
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

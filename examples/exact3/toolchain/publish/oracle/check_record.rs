// Include the original Signer::record_path body against the same PathBuf.
use crate::{driver, xtc};
use std::{
    ffi::OsString,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::PathBuf,
};
struct Signer {
    records: PathBuf,
}
include!("record_method.rs");
pub fn compare(seed: u64, other: u64, i: u64) -> bool {
    let mut bytes = seed.to_le_bytes();
    if i % 3 == 0 {
        bytes[0] = b'/';
    }
    if i % 5 == 0 {
        bytes[7] = b'/';
    }
    let root = &bytes[..(i % 9) as usize];
    let name = match i % 11 {
        0 => String::new(),
        1 => format!("/{other:x}"),
        2 => format!("//{other}/"),
        3 => format!("../{other}"),
        4 => format!("a\0{other}"),
        5 => format!("é/{other}"),
        _ => format!("{other:064x}"),
    };
    let signer = Signer {
        records: PathBuf::from(OsString::from_vec(root.to_vec())),
    };
    let expected = signer.record_path(&name);
    let actual = driver::record_path(&signer.records, &name);
    // Compare raw bytes, since Path equality can normalize redundant separators.
    let want = expected.as_os_str().as_bytes();
    assert_eq!(
        actual.as_os_str().as_bytes(),
        want,
        "root={root:?} name={name:?}"
    );
    let mut short = [0xa5; 80];
    let n = xtc::xtc_record_path(root, name.as_bytes(), &mut short[..want.len() - 1]).unwrap();
    assert_eq!(n, want.len() as u64, "root={root:?} name={name:?}");
    assert_eq!(
        short, [0xa5; 80],
        "short output edited for {root:?} {name:?}"
    );
    true
}

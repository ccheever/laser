use super::{driver, json, Result};
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};

const CWD: &u8 = &8;
mod exact_trust {
    pub const ROOT_LIMIT: usize = super::ROOT_LIMIT;
}
fn directory(_: &u8, path: &Path) -> Result<u8> {
    assert_eq!(path, Path::new("/"));
    Ok(9)
}
fn read_at(parent: &u8, path: &Path, limit: u64, kind: &str, code: &str) -> Result<Vec<u8>> {
    assert_eq!((kind, code), ("initial trust root", "toolchain.trust-refused"));
    assert_eq!(limit, ROOT_LIMIT as u64);
    Ok([&[*parent][..], path.as_os_str().as_bytes()].concat())
}
include!("parent_reference.rs");

pub fn compare(raw: &[u8], emit: bool) -> bool {
    let path = Path::new(OsStr::from_bytes(raw));
    let expected = read_initial_root(path).unwrap();
    let actual = driver::parent_read(1, path, |op, name, limit| {
        read_at(&(op as u8), name, limit, "initial trust root", "toolchain.trust-refused")
    }).unwrap();
    assert_eq!(expected, actual, "root {raw:?}");
    if emit {
        println!("{}", json!(["parent",1,raw,expected[0],&expected[1..],ROOT_LIMIT]));
    }
    expected[0] == 9
}

pub fn cases() {
    for raw in [
        b"" as &[u8], b".", b"..", b".root", b".//./root", b"./../root/.",
        b"./a//./b/./", b"/", b"///", b"//./", b"/./.x", b"/../root",
        b"//a//./b///.", b"dir/./", b"/\xff/.//\xfe", b"./\xff", b"\0",
    ] {
        compare(raw, true);
    }
    let path = Path::new("name.json");
    let result = driver::parent_read(2, path, |op, parent, limit| {
        assert_eq!(op, 10);
        assert_eq!(parent, Path::new("commits"));
        assert_eq!(limit, super::release::RECORD_LIMIT);
        println!("{}", json!(["parent",2,path.as_os_str().as_bytes(),op,parent.as_os_str().as_bytes(),limit]));
        Ok(Vec::new())
    });
    result.unwrap();
}

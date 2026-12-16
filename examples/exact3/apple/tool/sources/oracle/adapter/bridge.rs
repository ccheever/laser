#![allow(dead_code, unused_imports)]
include!(concat!(env!("AT_SOURCES_DIR"), "/abi/sources.rs"));

fn raw(mut write: impl FnMut(&mut [u8]) -> Result<i64, LaserError>) -> Vec<u8> {
    let mut dst = Vec::new();
    let mut n = write(&mut dst).unwrap();
    if n < 0 {
        dst.resize(u32::try_from(-n).unwrap() as usize, 0);
        n = write(&mut dst).unwrap();
    }
    assert_eq!(n, dst.len() as i64);
    dst
}

pub fn bytes(write: impl FnMut(&mut [u8]) -> Result<i64, LaserError>) -> String {
    String::from_utf8(raw(write)).unwrap()
}

pub fn path(
    base: &std::path::Path,
    mut write: impl FnMut(&[u8], &mut [u8]) -> Result<i64, LaserError>,
) -> std::path::PathBuf {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    std::ffi::OsString::from_vec(raw(|dst| write(base.as_os_str().as_bytes(), dst))).into()
}

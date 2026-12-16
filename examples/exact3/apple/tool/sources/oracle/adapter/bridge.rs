#![allow(dead_code,unused_imports)]
include!(concat!(env!("AT_SOURCES_DIR"),"/abi/sources.rs"));

pub fn bytes(mut write:impl FnMut(&mut [u8])->Result<i64,LaserError>)->String {
    let mut dst=Vec::new();
    let mut n=write(&mut dst).unwrap();
    if n<0 {
        dst.resize(u32::try_from(-n).unwrap() as usize,0);
        n=write(&mut dst).unwrap();
    }
    assert_eq!(n,dst.len() as i64);
    String::from_utf8(dst).unwrap()
}

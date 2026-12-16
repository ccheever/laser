use crate::{error, io, Result};
use std::{cell::RefCell, path::{Path, PathBuf}};
#[derive(PartialEq, Debug)]
struct File;
enum Held { Nothing, File(u64), Other }
#[derive(PartialEq, Debug)]
struct Staged<'a>(&'a File, Vec<u8>);
#[derive(PartialEq, Debug)]
struct Pending<'a>(PathBuf, Staged<'a>, usize, Option<&'static str>);
thread_local! {
    static HOST: RefCell<(u8, Vec<u8>, Vec<u8>)> = const { RefCell::new((0, Vec::new(), Vec::new())) };
}
fn log(tag: u8) -> (u8, Vec<u8>) {
    HOST.with(|h| {
        let mut h = h.borrow_mut();
        h.2.push(tag);
        (h.0, h.1.clone())
    })
}
fn look(_: &File, p: &Path) -> Result<Held> {
    assert_eq!(p, Path::new("object"));
    let (tag, bytes) = log(1);
    Ok(match tag {
        0 => return Err(io("stat")),
        1 | 7 => Held::Nothing,
        2 => Held::Other,
        3 => Held::File(bytes.len() as u64 + (1 << 32)),
        _ => Held::File(bytes.len() as u64),
    })
}
fn read_at(_: &File, p: &Path, limit: u64, label: &str, code: &str) -> Result<Vec<u8>> {
    let (tag, mut bytes) = log(2);
    assert_eq!(p, Path::new("object"));
    assert_eq!((limit, label, code), (bytes.len() as u64, "immutable", "toolchain.io"));
    match tag {
        4 => return Err(io("read")),
        5 => bytes.push(1),
        6 if !bytes.is_empty() => bytes[0] ^= 1,
        _ => {}
    }
    Ok(bytes)
}
impl<'a> Staged<'a> {
    fn new(dir: &'a File, bytes: &[u8]) -> Result<Self> {
        if log(3).0 == 7 { return Err(io("stage")); }
        Ok(Self(dir, bytes.to_vec()))
    }
}
include!("reference_held.rs");
include!("held_driver.rs");
pub fn compare(n: u64, t: u64) -> bool {
    let bytes = t.to_le_bytes();
    let data = &bytes[..(n.rotate_left(15) % 9) as usize];
    let invoke = |port| {
        HOST.with(|h| *h.borrow_mut() = ((n % 11) as u8, data.to_vec(), vec![]));
        let path = PathBuf::from("object");
        let result = if port { Pending::xtc_new(&File, &File, path, data) }
            else { Pending::new(&File, &File, path, data) };
        (result.map_err(error), HOST.with(|h| h.take().2))
    };
    let want = invoke(false);
    let got = invoke(true);
    assert_eq!(want, got, "immutable object {n} {t}");
    got.0.is_ok()
}

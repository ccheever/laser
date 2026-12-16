use crate::{io, error, Result};
use std::{cell::RefCell, fs::Permissions, os::unix::fs::PermissionsExt, path::{Path, PathBuf}};
struct Signer { path: PathBuf, records: PathBuf }
struct File;
struct Stage;
struct Ledger { bytes: Vec<u8> }
type Trace = Vec<(String, Vec<u8>)>;
thread_local! {static LOG: RefCell<(usize,Trace)> = const { RefCell::new((0, Vec::new())) };}
fn event(path: &Path, data: &[u8]) -> Result<()> {
    LOG.with(|cell| {
        let mut log = cell.borrow_mut();
        log.1.push((path.to_str().unwrap().into(), data.into()));
        if log.0 == log.1.len() { Err(io("failed")) } else { Ok(()) }
    })
}
fn observe(tag: &str, what: &str, n: usize) {
    assert_eq!((tag, what, n), ("write", "ledger", 17));
}
fn sync(path: &Path) -> Result<()> { event(path, &[]) }
fn staged_file(parent: &Path, bytes: &[u8], mode: Permissions) -> Result<Stage> {
    assert_eq!(mode.mode(), 0o600);
    event(parent, bytes)?;
    Ok(Stage)
}
impl Stage {
    fn persist(self, path: &Path) -> std::result::Result<(), &'static str> {
        event(path, &[]).map_err(|_| "persist")
    }
}
fn sync_after_replace(_: &File, what: &str) -> Result<()> {
    event(Path::new(what), &[])
}
mod stock {
    use super::*;
    include!("reference_durable.rs");
}
include!("durable_driver.rs");
pub fn compare(n: u64, t: u64) -> bool {
    let signer = Signer { path: "key/ledger".into(), records: "key/records".into() };
    let row = t.to_le_bytes();
    let mut data = n.to_le_bytes().to_vec();
    data.extend(row);
    data.push(b'\n');
    let invoke = |port| {
        LOG.with(|log| log.borrow_mut().0 = (n % 4) as usize);
        let path = &signer.path;
        let home = path.parent().unwrap();
        let append = n & 1024 != 0;
        let file = if t & 256 == 0 { path.as_path() } else { Path::new("key/records/pin") };
        let result = if port {
            if append {
                Durable::append(home, &data, path, &File)
            } else {
                Durable::settle(file, &signer.records, home)
            }.map(Durable::consume)
        } else {
            stock::run(append, &signer, file, Ledger { bytes: n.to_le_bytes().to_vec() }, &row)
        };
        let events = LOG.with(|log| std::mem::take(&mut log.borrow_mut().1));
        (result.map_err(error), events)
    };
    let want = invoke(false);
    let got = invoke(true);
    assert_eq!(want, got, "durability {n} {t}");
    got.0.is_ok()
}

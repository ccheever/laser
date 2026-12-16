use crate::{refusal, Result};
use std::{
    cell::RefCell, fs, os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};
const RECEIPT_BYTES: usize = 72;
const TRUST_RECEIPT_BYTES: usize = 225;
type Event = (u32, PathBuf, Vec<u8>);
thread_local! {
    static LOG: RefCell<(usize, Vec<Event>)> = const { RefCell::new((0, Vec::new())) };
}
fn log(tag: u32, path: &Path, data: &[u8]) -> Result<()> {
    LOG.with(|cell| {
        let mut state = cell.borrow_mut();
        state.1.push((tag, path.to_owned(), data.to_owned()));
        if state.0 == state.1.len() { Err(refusal("test.host", "fault")) } else { Ok(()) }
    })
}
struct Backup { receipt: PathBuf, trust_receipt: PathBuf }
struct Signer { directory: Directory }
struct Directory;
struct Stage(Vec<u8>);
impl Directory {
    fn sync_all(&self) -> Result<()> { log(2, Path::new("dir"), &[]) }
}
fn observe(op: &str, name: &str, n: usize) {
    assert_eq!((op, name, n), ("backup", "completed", 1));
    log(3, Path::new("done"), &[]).unwrap();
}
fn staged_file(dir: &Path, data: &[u8], mode: fs::Permissions) -> Result<Stage> {
    log(mode.mode(), dir, data)?;
    Ok(Stage(data.to_owned()))
}
impl Stage {
    fn persist(self, path: &Path) -> std::result::Result<(), &'static str> {
        log(1, path, &self.0).map_err(|_| "persist")
    }
}
include!("reference_receipts.rs");
include!("receipt_driver.rs");
pub fn compare(n: u64, t: u64) -> bool {
    let store = Backup { receipt: "a/file".into(), trust_receipt: "a/trust".into() };
    let signer = Signer { directory: Directory };
    let receipt = [n as u8; RECEIPT_BYTES];
    let extra = (n & 256 != 0).then_some([t as u8; TRUST_RECEIPT_BYTES]);
    let invoke = |port| {
        let stops = if extra.is_some() { 6 } else { 4 };
        LOG.with(|cell| cell.borrow_mut().0 = t as usize % stops);
        let failed = || refusal("toolchain.backup-failed", "failed");
        let value = if port {
            store.xtc_install_receipts(&signer, receipt, extra, failed)
        } else {
            store.original(&signer, receipt, extra, failed)
        }.map_err(|e| (e.code, e.reason, e.remedy));
        let calls = LOG.with(|cell| std::mem::take(&mut cell.borrow_mut().1));
        (value, calls)
    };
    let want = invoke(false);
    let got = invoke(true);
    assert_eq!(got, want, "receipt {n} {t}");
    got.0.is_ok()
}

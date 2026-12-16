use crate::{error, io, Result};
use std::{cell::RefCell, path::{Path, PathBuf}};
struct File;
struct Staged<'a>(&'a File, bool);
struct Pending<'a>(PathBuf, Staged<'a>, usize, Option<&'static str>);
thread_local! {static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };}
fn log(value: String) { LOG.with(|cell| cell.borrow_mut().push(value)); }
macro_rules! println { ($($arg:tt)*) => { log(format!($($arg)*)) }; }
fn observe(op: &str, what: &str, n: usize) {
    log(format!("{op} {what} {n}"));
}
impl Staged<'_> {
    fn install(self, dir: &File, path: &Path) -> Result<()> {
        assert!(std::ptr::eq(self.0, dir));
        log(format!("install {}", path.display()));
        if self.1 { Err(io("rename")) } else { Ok(()) }
    }
}
include!("reference_staged.rs");
include!("staged_driver.rs");
pub fn compare(n: u64, t: u64) -> bool {
    let dir = File;
    let seen = match n % 3 {
        0 => None,
        1 => Some("other bytes"),
        _ => Some("something else"),
    };
    let shown = if n & 4 == 0 { "" } else { "commits/" };
    let invoke = |port| {
        let p = Pending("a/b".into(), Staged(&dir, t & 2 == 0), n as usize, seen);
        let result = if port { p.xtc_install(&dir, shown) } else { p.install(&dir, shown) };
        (result.map_err(error), LOG.with(|cell| cell.take()))
    };
    let want = invoke(false);
    let got = invoke(true);
    assert_eq!(want, got, "stage install {n} {t}");
    got.0.is_ok()
}

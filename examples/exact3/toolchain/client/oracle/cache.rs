// Instrument only metadata and filesystem operations of the stock
// confirm/commit/drop bodies. The K overlay uses the same observations.
use crate::{refuse, Result};
use std::cell::RefCell;
thread_local! {static LOG: RefCell<Vec<u32>>=const{RefCell::new(Vec::new())};}
fn event(n: u32) -> std::result::Result<(), ()> {
    LOG.with(|l| l.borrow_mut().push(n));
    if n % 2 == 1 {
        Err(())
    } else {
        Ok(())
    }
}
mod local {
    pub const CHANGED: &str = "changed";
}
mod fs {
    use super::event;
    #[derive(Clone, Copy)]
    pub struct Metadata(pub u64, pub u64);
    impl Metadata {
        pub fn dev(self) -> u64 {
            self.0
        }
        pub fn ino(self) -> u64 {
            self.1
        }
    }
    pub fn metadata(path: &Option<Metadata>) -> Result<Metadata, ()> {
        path.ok_or(())
    }
    pub fn remove_dir_all(i: &u32) -> Result<(), ()> {
        event(256 + *i)
    }
    pub fn remove_file(i: &u32) -> Result<(), ()> {
        event(512 + *i)
    }
    pub fn remove_dir(i: &u32) -> Result<(), ()> {
        event(768 + *i)
    }
}
mod cache {
    pub fn restamp(i: &u32, complete: u32, a: bool, b: bool) -> Result<(), ()> {
        assert_eq!((*i, true, true), (complete, a, b));
        super::event(1024 + *i)
    }
}
struct Lock(Option<fs::Metadata>);
impl Lock {
    fn metadata(&self) -> std::result::Result<fs::Metadata, ()> {
        self.0.ok_or(())
    }
}
macro_rules! model {
    () => {
        struct CacheUpdate {
            cache: Option<fs::Metadata>,
            _lock: Option<Lock>,
            committed: bool,
            installed: Vec<u32>,
            linked: Vec<u32>,
            created: Vec<u32>,
            restamp: Vec<(u32, u32)>,
        }
    };
}
macro_rules! initial {
    ($f:ident,$lens:ident,$held:ident,$named:ident) => {
        CacheUpdate {
            cache: $named,
            _lock: ($f & 1 != 0).then_some(Lock($held)),
            committed: $f & 2 != 0,
            installed: (0..$lens[0]).collect(),
            linked: (0..$lens[1]).collect(),
            created: (0..$lens[2]).collect(),
            restamp: (0..$lens[3]).map(|i| (i, i)).collect(),
        }
    };
}
macro_rules! execute {
    () => {
        pub fn run(
            f: u32,
            lens: [u32; 4],
            held: Option<fs::Metadata>,
            named: Option<fs::Metadata>,
        ) -> (bool, Vec<u32>) {
            let mut u = initial!(f, lens, held, named);
            let same = u.confirm().is_ok();
            if f & 4 != 0 {
                u.commit()
            }
            drop(u);
            (same, LOG.with(|l| l.take()))
        }
    };
}
mod reference {
    use super::*;
    model!();
    include!("reference_cache.rs");
    execute!();
}
mod overlay {
    use super::*;
    model!();
    include!("cache_driver.rs");
    impl CacheUpdate {
        fn confirm(&self) -> Result<()> {
            self.xtc_confirm()
        }
        fn commit(&mut self) {
            self.committed = true;
            self.xtc_drain(true);
        }
    }
    impl Drop for CacheUpdate {
        fn drop(&mut self) {
            self.xtc_drain(false)
        }
    }
    execute!();
}
pub fn trial(f: u32, lens: [u32; 4], id: [u64; 4], emit: bool) -> bool {
    let held = (f & 8 != 0).then_some(fs::Metadata(id[0], id[1]));
    let named = (f & 16 != 0).then_some(fs::Metadata(id[2], id[3]));
    let reference = reference::run(f, lens, held, named);
    assert_eq!(overlay::run(f, lens, held, named), reference);
    if emit {
        println!("{}", serde_json::json!(["cache", f, lens, id, reference]));
    }
    reference.0
}

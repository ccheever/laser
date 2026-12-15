// Compare the original finish/restore bodies with the K request stream.
// Use the same operation completions for both, including identity changes
// during sync and secondary errors during restoration.
use super::{refuse, Refusal, Result};
use std::cell::RefCell;
mod rustix {
    pub mod io {
        pub type Result<T> = std::result::Result<T, super::super::Errno>;
    }
}
#[derive(PartialEq, Eq, Clone, Copy)]
enum Errno {
    NOENT,
    Other,
}
const APP_NAME: &str = "app.json";
const PENDING: &str = "journal";
struct File {
    kind: u32,
    fail: u32,
    ops: RefCell<Vec<[u32; 2]>>,
}
impl File {
    fn call(&self, op: u32) -> std::result::Result<(), usize> {
        let mut log = self.ops.borrow_mut();
        let i = log.len();
        let fault = op != 13 && self.fail & (1 << i) != 0;
        log.push([op, u32::from(fault)]);
        if fault {
            Err(i + 1)
        } else {
            Ok(())
        }
    }
    fn sync_all(&self) -> std::result::Result<(), usize> {
        self.call(10)
    }
}
fn io(ticket: usize) -> Refusal {
    refuse("io", ticket)
}
fn changed() -> Refusal {
    refuse("changed", 0)
}
fn remove(app: &File, name: &str) -> Result<()> {
    app.call(if name == PENDING { 12 } else { 11 }).map_err(io)
}
mod release {
    pub fn sync_after_replace(app: &super::File, _: &str) -> super::Result<()> {
        app.call(6).map_err(super::io)
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Identity(u32);
impl Identity {
    fn named(app: &File, name: &str) -> rustix::io::Result<Self> {
        if app.ops.borrow().is_empty() {
            app.ops.borrow_mut().push([1, app.kind]);
            return match app.kind {
                0 => Ok(Self(0)),
                1 => Ok(Self(1)),
                2 => Err(Errno::NOENT),
                _ => Err(Errno::Other),
            };
        }
        let stage = name != APP_NAME;
        app.call(if stage { 8 } else { 9 })
            .map_err(|_| Errno::Other)?;
        Ok(Self(u32::from(stage)))
    }
}
struct Recorded {
    identity: Identity,
}
impl Recorded {
    fn matches(&self, app: &File, name: &str) -> bool {
        let op = if self.identity == Identity(0) {
            4
        } else if name == APP_NAME {
            3
        } else {
            2
        };
        app.call(op).is_ok()
    }
}
struct Commit<'a, F: FnOnce()>(&'a File, Option<F>);
impl<F: FnOnce()> Commit<'_, F> {
    fn disarm(&mut self) {
        self.0.call(13).unwrap();
        self.1 = None;
    }
}
impl<F: FnOnce()> Drop for Commit<'_, F> {
    fn drop(&mut self) {
        if let Some(f) = self.1.take() {
            f()
        }
    }
}
struct Pending {
    stage: String,
    stamp: Recorded,
    original: Recorded,
}
impl Pending {
    fn saved_file(&self) -> Refusal {
        refuse("saved", 0)
    }
    fn cleanup_pending(&self, _: &File, e: Refusal) -> Refusal {
        refuse("cleanup", e.reason)
    }
    fn unrestored(&self, e: Refusal) -> Refusal {
        refuse("restore", e.reason)
    }
    fn exchange(&self, app: &File) -> Result<()> {
        app.call(7).map_err(io)
    }
    fn confirm_checkpoint(&self, app: &File) -> Result<()> {
        app.call(5).map_err(io)
    }
}
include!("reference_exchange.rs");
include!("exchange_driver.rs");
fn run(kind: u32, fail: u32, k: bool) -> (Vec<[u32; 2]>, bool, u32, u32) {
    let f = File {
        kind,
        fail,
        ops: RefCell::new(Vec::new()),
    };
    let p = Pending {
        stage: "new".into(),
        stamp: Recorded {
            identity: Identity(1),
        },
        original: Recorded {
            identity: Identity(0),
        },
    };
    let mut committed = false;
    let r = {
        let mut c = Commit(&f, Some(|| committed = true));
        if k {
            p.xtc_finish(&f, &mut c)
        } else {
            p.finish(&f, &mut c)
        }
    };
    let (tag, ticket) = match r {
        Ok(()) => (0, 0),
        Err(e) => (
            match e.code {
                "saved" => 1,
                "changed" => 2,
                "io" => 3,
                "restore" => 4,
                "cleanup" => 5,
                _ => unreachable!(),
            },
            e.reason.parse().unwrap(),
        ),
    };
    (f.ops.into_inner(), committed, tag, ticket)
}
pub fn trial(kind: u32, fail: u32, emit: bool) -> bool {
    let answer = run(kind, fail, false);
    assert_eq!(run(kind, fail, true), answer, "{kind} {fail}");
    if emit {
        println!("{}", serde_json::json!(["exchange", answer]));
    }
    answer.2 == 0
}
pub fn fixed() {
    use std::collections::BTreeSet;
    let mut seen = BTreeSet::new();
    for kind in 0..4 {
        for fail in 0..1 << 17 {
            let answer = run(kind, fail, false);
            if seen.insert(answer) {
                trial(kind, fail, true);
            }
        }
    }
}

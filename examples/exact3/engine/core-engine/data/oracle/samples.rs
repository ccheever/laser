// Exercise the original implementation with independently controlled session
// refusals, authority and ticket state. The live campaign also runs with the
// actual plan and engine in the integration harness.
extern crate self as exact_core_plan;
extern crate self as exact_plan;
use std::collections::BTreeMap;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Verdict {
    Accepted,
    AppRefused,
    OwnerGone,
    Dropped,
    CommitRefused,
    Cancelled,
}
pub struct Value(bool);
#[derive(Clone, Copy)]
struct Work(u64);
impl Work {
    fn ticket(self) -> u64 {
        self.0
    }
}
pub struct Capability {
    record: Work,
}
pub enum WorkTarget {
    Resource(usize),
}
struct Session(Option<usize>);
impl Session {
    fn work_target(&self, _: Work) -> Option<WorkTarget> {
        self.0.map(WorkTarget::Resource)
    }
    fn publish_module_value(&mut self, _: Work, v: Value) -> Result<(), ()> {
        v.0.then_some(()).ok_or(())
    }
}
struct Status(u32);
impl Status {
    fn changed(&mut self, routed: bool) {
        assert!(!routed);
        self.0 += 1;
    }
}
struct View {
    status: Status,
}
pub struct CoreEngine<const DATA: bool, const EDITS: bool, const ROUTES: bool, const SELECT: u32> {
    admitted: bool,
    module_samples: BTreeMap<usize, (u64, u64)>,
    session: Option<Session>,
    view: View,
}
impl<const D: bool, const E: bool, const R: bool, const S: u32> CoreEngine<D, E, R, S> {
    fn check_reply_admitted_data(&self, _: &Capability) -> Result<(), Verdict> {
        self.admitted.then_some(()).ok_or(Verdict::Cancelled)
    }
}
#[path = "subscriptions.rs"]
mod subscriptions;

fn engine<const D: bool>() -> CoreEngine<D, false, false, 0> {
    CoreEngine {
        admitted: true,
        module_samples: BTreeMap::new(),
        session: Some(Session(Some(0))),
        view: View { status: Status(0) },
    }
}

#[cfg(not(bench))]
fn main() {
    let mut on = engine::<true>();
    let mut off = engine::<false>();
    let mut cases = vec![
        (0, 1, 1, false, 0),
        (0, 1, 1, true, 0),
        (0, 1, 1, true, 0),
        (0, 1, 3, true, 0),
        (0, 1, 2, true, 0),
        (0, 1, 3, true, 1),
        (0, 2, 1, true, 0),
        (0, 2, 2, true, 2),
        (0, 2, 2, true, 3),
        (0, 2, 2, true, 4),
        (1, 0, 1, true, 0),
        (0, 2, 2, true, 0),
        (1, 0, 0, true, 0),
        (1, 0, u64::MAX, true, 0),
        (1, u64::MAX, 1, true, 0),
    ];
    let mut seed = 341u64;
    for _ in 0..64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        cases.push((
            (seed >> 32) as usize % 3,
            seed % 3,
            (seed >> 35) % 4,
            seed & 4 == 0,
            0,
        ));
    }
    for (i, t, s, ok, mode) in cases {
        on.admitted = mode != 1;
        on.session = (mode != 2).then_some(Session((mode != 3).then_some(i)));
        let cap = Capability { record: Work(t) };
        let v = if mode == 4 {
            off.publish_module_value(&cap, s, Value(ok))
        } else {
            on.publish_module_value(&cap, s, Value(ok))
        };
        let (ticket, seq) = on.module_samples.get(&i).copied().unwrap_or_default();
        println!(
            "{i} {t} {s} {ok} {mode} {v:?} {ticket} {seq} {}",
            on.view.status.0
        );
    }
}
#[cfg(bench)]
include!("bench.rs");

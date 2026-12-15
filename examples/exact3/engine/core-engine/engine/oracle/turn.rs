#![allow(dead_code, unused_assignments, unused_variables)]
use std::cell::Cell;
use std::rc::Rc;
type Arrival = u64;
type Cause = String;
type Write = u32;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Verdict { Accepted, CommitRefused, Blocked, Ended }

#[derive(Clone)]
struct Trace(Rc<Cell<u32>>);
impl Trace {
    fn note(&self, n: u32) { self.0.set(self.0.get() * 8 + n); }
    fn take(&self) -> u32 { self.0.replace(0) }
    fn commit_arrival(&mut self, arrival: Option<Arrival>) {
        self.note(6);
        assert!(arrival == Some(u64::MAX) || arrival.is_none());
    }
    fn forget_outcomes(&mut self) { self.note(3); }
}
struct Log { turns: Trace }
impl Log {
    fn forget(&mut self, before: u64) -> u64 {
        self.turns.note(1);
        assert_eq!(before, 1 << 40);
        1 << 39
    }
}
struct Timing { arm: Trace, clock: Option<Box<dyn FnMut() -> f64>> }
struct Engine {
    trace: Trace, url: String, retired: bool, log: Log, timing: Timing, session: Option<Trace>,
}
mod journal {
    use super::*;
    fn check_arrival(arrival: Option<u64>) -> u32 {
        if let Some(value) = arrival { assert_eq!(value, u64::MAX); 1 } else { 0 }
    }
    pub(super) fn record_with_arrival(
        turns: &mut Trace, index: u64, url: &str, cause: Cause, verdict: Verdict,
        writes: Vec<Write>, effects: u64, arrival: Option<Arrival>,
    ) {
        turns.note(4);
        assert_eq!(index, 1 << 42);
        assert_eq!(url, "/file");
        assert_eq!(effects, 1 << 38);
        assert_eq!(writes, [4, 8, 15]);
        assert_eq!(cause, format!("{verdict:?}:{}", check_arrival(arrival)));
    }
}
impl Engine {
    fn work_events(&mut self) -> u64 { self.trace.note(1); 1 << 38 }
    fn recorded(&self) -> u64 { self.trace.note(2); 1 << 42 }
    fn record_dev_detail(&mut self, n: u64, a: Option<String>, b: Option<String>, count: usize) {
        self.trace.note(5);
        assert_eq!((n, a, b, count), (1 << 42, None, None, 3));
    }
    fn retire_clock_arm(&mut self) { self.trace.note(7); }
    fn forget_dev_details(&mut self, n: u64) {
        self.trace.note(2);
        assert_eq!(n, 1 << 39);
    }
    fn lend_clock(&mut self, mut clock: Box<dyn FnMut() -> f64>) -> Verdict {
        assert_eq!(clock(), 17.);
        self.trace.note(1);
        Verdict::Blocked
    }
    // PINNED_METHODS
}
fn main() {
    for flags in 0u32..8 {
        for (code, verdict) in [Verdict::Accepted, Verdict::CommitRefused, Verdict::Blocked, Verdict::Ended].into_iter().enumerate() {
            let t = Trace(Rc::new(Cell::new(0)));
            let mut e = Engine {
                trace: t.clone(), url: "/file".into(), retired: flags & 1 != 0,
                log: Log { turns: t.clone() }, timing: Timing { arm: t.clone(), clock: None },
                session: (flags & 2 != 0).then(|| t.clone()),
            };
            let arrival = (flags & 4 != 0).then_some(u64::MAX);
            let cause = format!("{verdict:?}:{}", u32::from(arrival.is_some()));
            e.record_with_arrival(cause, verdict, vec![4, 8, 15], arrival);
            let journal = t.take();
            e.forget_turns(1 << 40);
            let forget = t.take();
            let clock = match e.live_clock(Box::new(|| 17.)) {
                Verdict::Ended => 0,
                Verdict::Blocked => 1,
                Verdict::Accepted => 2,
                _ => unreachable!(),
            };
            assert_eq!(t.take(), u32::from(clock == 1));
            assert_eq!(e.timing.clock.as_mut().map(|clock| clock()), (clock == 2).then_some(17.));
            let config = u32::from(cfg!(not(exact_core_no_std)))
                | (u32::from(cfg!(feature = "development")) << 1)
                | (u32::from(cfg!(exact_core_product)) << 2);
            println!("[{config},{flags},{code},{journal},{forget},{clock}]");
        }
    }
}

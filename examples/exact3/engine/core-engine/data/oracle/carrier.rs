// Run the pinned driver verbatim with deterministic external effect providers.
extern crate self as exact_engine_api;
extern crate self as exact_js_api;
extern crate self as exact_js_ibex;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
pub struct EngineConfig;
pub struct LocalCall;
pub struct LocalRequest;
pub struct IbexAppCarrier(Rc<RefCell<Vec<u32>>>);
pub struct Call {
    capability: u32,
}
pub type Verdict = u32;
type Log = Rc<RefCell<Vec<u32>>>;
pub struct CoreEngine<const D: bool, const E: bool, const R: bool, const S: u32> {
    plan: Box<Log>,
    log: Log,
    rounds: u32,
    width: u32,
    fence: u32,
    polls: u32,
    reject: u32,
    turn: Cell<u32>,
}
pub trait Engine {
    type Capability;
    fn deliver(&mut self, c: &Self::Capability, r: u32) -> Verdict;
}
pub mod data {
    pub type Capability = u32;
    pub trait DataPath {
        fn released_calls(&mut self) -> Vec<super::Call>;
        fn check_reply_admitted(&self, c: &u32) -> Result<(), ()>;
    }
}
impl IbexAppCarrier {
    fn from_plan(plan: Log, bytes: Vec<u8>, _: EngineConfig) -> Result<Self, String> {
        assert_eq!(bytes, [1]);
        Ok(Self(plan))
    }
    fn answer(&mut self, c: &Call) -> u32 {
        self.0.borrow_mut().push(500 + c.capability);
        c.capability
    }
}
impl<const D: bool, const E: bool, const R: bool, const S: u32> CoreEngine<D, E, R, S> {
    fn sync_auth_fence(&mut self) -> bool {
        self.polls += 1;
        let f = self.fence == self.polls;
        self.log.borrow_mut().push(100 + f as u32);
        f
    }
}
type Test = CoreEngine<true, true, true, 0>;
impl Engine for Test {
    type Capability = u32;
    fn deliver(&mut self, c: &u32, r: u32) -> u32 {
        assert_eq!(*c, r);
        self.log.borrow_mut().push(700 + r);
        r
    }
}
impl data::DataPath for Test {
    fn released_calls(&mut self) -> Vec<Call> {
        let n = if self.turn.get() < self.rounds {
            self.width
        } else {
            0
        };
        self.turn.set(self.turn.get() + 1);
        self.log.borrow_mut().push(200 + n);
        (0..n).map(|capability| Call { capability }).collect()
    }
    fn check_reply_admitted(&self, c: &u32) -> Result<(), ()> {
        self.log.borrow_mut().push(400 + *c);
        if *c == self.reject {
            Err(())
        } else {
            Ok(())
        }
    }
}
mod ibex_carrier;
fn main() {
    let mut cases = vec![
        (0, 1, 1, 9),
        (1, 1, 0, 9),
        (1, 3, 0, 1),
        (2, 2, 2, 0),
        (2, 3, 3, 9),
        (1, 1, 1, 9),
        (65, 1, 0, 9),
    ];
    let mut seed = 917u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push((
            1 + seed % 3,
            1 + (seed >> 4) % 4,
            (seed >> 10) % 8,
            (seed >> 15) % 5,
        ));
    }
    for (rounds, width, fence, reject) in cases {
        let log = Log::default();
        let mut engine = Test {
            plan: Box::new(log.clone()),
            log: log.clone(),
            rounds,
            width,
            fence,
            polls: 0,
            reject,
            turn: Cell::new(0),
        };
        let mut carrier = engine.open_ibex_carrier(vec![1], EngineConfig).unwrap();
        let (v, f) = ibex_carrier::drive_ibex_calls_with_fence(&mut engine, &mut carrier);
        println!(
            "{rounds} {width} {fence} {reject} {f} {:?} {:?}",
            v,
            log.borrow()
        );
    }
}

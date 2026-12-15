#![allow(dead_code, unused_variables, unused_assignments)]
use std::collections::VecDeque;
use std::cell::RefCell;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Verdict { Accepted, Idle, Dropped, Ended, Refused, Due, NoAdmission, Fired }
#[derive(Debug)]
enum Event {
    Back,
    Press { node: u32 },
    Text { node: u32 },
    Clock { by_ms: u32 },
    Shown { revision: u32, generation: u32, input: Box<Self> },
}
enum Cause { Event(Event) }
struct Item {
    event: Event,
    wake: Option<(u32, u32)>,
    arrival: Option<u32>,
    arrival_ms: Option<u32>,
    order: u32,
    captured: bool,
    secure: bool,
}
mod exact_core_plan { pub const TIMERS: u32 = 1; }
mod exact_scene {
    #[derive(Copy, Clone)]
    pub struct Target;
    impl Target {
        pub fn new(r: u32, n: u32, g: u32) -> Self {
            assert_eq!((r,n,g), (7,9,13));
            Self
        }
    }
    pub struct Snapshot;
    impl Snapshot { pub fn accepts_target() {} }
}
mod input {
    pub fn mask(_: &mut super::Event, writes: &mut Vec<u8>) { writes.push(2); }
}

struct Probe<const DATA: bool, const SELECT: u32, const ROUTES: bool> {
    bits: u32,
    trace: RefCell<Vec<u8>>,
    queue: VecDeque<Item>,
    session: Option<()>,
    back_fences: ((), (), Verdict),
}

impl<const DATA: bool, const SELECT: u32, const ROUTES: bool> Probe<DATA, SELECT, ROUTES> {
    fn effect(&self, n: u8) { self.trace.borrow_mut().push(n); }
    fn sync_auth_fence(&mut self) { self.effect(1) }
    fn advance_back_fence_on_pop(&mut self) -> Option<Option<u64>> {
        self.effect(2);
        (self.bits & 1 != 0).then_some((self.bits & 2 != 0).then_some(u64::MAX))
    }
    fn fire_deadline(&mut self, _: u32, _: u32) -> Verdict {
        self.effect(3);
        Verdict::Fired
    }
    fn admit_shown_input(&mut self, e: Event, captured: bool) -> Result<Event, Verdict> {
        self.effect(4);
        if captured { Err(Verdict::NoAdmission) } else { Ok(e) }
    }
    fn settle_timed_arrival(&mut self, a: &mut Option<u32>, _: u32) -> Verdict {
        self.effect(5);
        *a = Some(7);
        if self.bits & 128 != 0 { Verdict::Due } else { Verdict::Accepted }
    }
    fn live_due(&mut self, _: u32) { self.effect(6) }
    fn clock_due(&mut self, _: u32) -> Option<Verdict> {
        self.effect(7);
        (self.bits & 128 != 0).then_some(Verdict::Due)
    }
    fn displayed(&self, _: exact_scene::Target, _: fn()) -> Option<()> {
        self.effect(8);
        (self.bits & 4 != 0).then_some(())
    }
    fn secure(&self, _: &Event) -> bool { self.effect(9); self.bits & 8 != 0 }
    fn dev_aim_input(&self, _: &Event) -> Option<(u32,u32,u32)> {
        self.effect(10);
        (self.bits & 16 != 0).then_some((1,2,3))
    }
    fn has_pending_dialog_show(&self) -> bool { self.effect(11); self.bits & 32 != 0 }
    fn back_top_visit(&self) -> Option<u64> {
        self.effect(12);
        match self.bits & 192 {
            0 => None,
            64 => Some(u64::MAX - 1),
            _ => Some(u64::MAX),
        }
    }
    fn dispatch(&mut self, input: &mut Event, writes: &mut Vec<u8>) -> Verdict {
        self.effect(13);
        assert!(!matches!(input, Event::Shown { .. }));
        writes.push(1);
        if self.bits & 64 != 0 { Verdict::Refused } else { Verdict::Accepted }
    }
    fn finish_timed_arrival(&mut self, commit: bool) { self.effect(14 + commit as u8); }
    fn recorded(&self) -> u64 { self.effect(16); 31 }
    fn record_with_arrival(&mut self, cause: Cause, verdict: Verdict, writes: Vec<u8>, arrival: Option<u32>) {
        self.effect(17);
        self.effect(verdict as u8 + 20);
        self.effect(arrival.unwrap_or_default() as u8 + 40);
        let Cause::Event(e) = cause;
        self.effect(50 + matches!(e, Event::Shown { .. }) as u8);
        self.trace.borrow_mut().extend(writes);
    }
    fn patch_dev_detail(&mut self, turn: u64, a: u32, b: u32, c: u32, secure: bool) {
        assert_eq!((turn,a,b,c), (31,1,2,3));
        self.effect(18 + secure as u8);
    }

    // RUN
}

fn trace<const D: bool, const S: u32, const R: bool>(bits: u32, tag: u32) {
    let shown = |e| Event::Shown { revision: 7, generation: 13, input: Box::new(e) };
    let event = match tag {
        0 => Event::Back,
        1 => shown(Event::Press { node: 9 }),
        2 => shown(Event::Text { node: 9 }),
        3 => shown(Event::Back),
        4 => Event::Clock { by_ms: 9 },
        _ => Event::Press { node: 9 },
    };
    let item = Item {
        event,
        wake: (tag == 6).then_some((1,2)),
        arrival: (bits & 16 != 0).then_some(1),
        arrival_ms: (bits & 4 != 0).then_some(12),
        order: 0,
        captured: tag == 7,
        secure: bits & 256 != 0,
    };
    let mut probe = Probe::<D,S,R> {
        bits,
        trace: RefCell::new(Vec::new()),
        queue: if tag == 8 { VecDeque::new() } else { VecDeque::from([item]) },
        session: (bits & 2 != 0).then_some(()),
        back_fences: ((),(),Verdict::Idle),
    };
    let v = probe.run();
    println!("[{bits},{tag},{},{},{},{:?}]", v as u32, probe.back_fences.2 as u32,
        probe.queue.len(), probe.trace.into_inner());
}

fn main() {
    for bits in 0..512 {
        for tag in 0..9 {
            trace::<false,0,false>(bits,tag);
            trace::<true,0,true>(bits,tag);
            trace::<false,1,true>(bits,tag);
        }
    }
}

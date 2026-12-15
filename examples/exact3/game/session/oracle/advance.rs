// Execute both stock control flows over effects that can stop at any call.
// Record the order before injecting failure. Payloads never enter this model.
use std::io::Write;
type Refusal = u32;
enum Seed {
    TimedClockSettled,
}
mod devices {
    pub struct DeviceTurn;
    impl DeviceTurn {
        pub fn advancing(_: u64) -> Self {
            Self
        }
    }
}
#[derive(Default)]
struct MockClock(bool);
impl MockClock {
    fn unsettled(&mut self) {
        self.0 = false;
    }
}
#[derive(Default)]
struct Driver {
    staged: bool,
    arriving: bool,
    arrive: Option<(fn(&mut Self) -> Result<(), Refusal>,)>,
    taped: Option<(fn(&mut Self, u64) -> Result<(), Refusal>,)>,
    clock: MockClock,
    nudged: bool,
    fail: u32,
    changed: bool,
    keep: bool,
    tick: u64,
    history: u64,
}
impl Driver {
    fn effect(&mut self, tag: u32) -> Result<(), Refusal> {
        self.history = self.history * 16 + tag as u64;
        if self.fail == tag {
            Err(tag)
        } else {
            Ok(())
        }
    }
    fn seeded(&self, _: Seed) -> bool {
        self.keep
    }
    fn sim_mut(&mut self) -> &mut Self {
        self
    }
    fn tick(&self) -> u64 {
        self.tick
    }
    fn follow(&mut self, _: devices::DeviceTurn) -> Result<(), Refusal> {
        self.effect(2)
    }
    fn settle(&mut self) -> Result<(), Refusal> {
        self.effect(3)
    }
    fn sync(&mut self, _: u64) {
        self.tick += self.changed as u64;
        self.effect(4).unwrap();
    }
    fn taped_timed(&mut self, _: u64) -> Result<u64, Refusal> {
        self.tick += self.changed as u64;
        self.effect(7)?;
        Ok(45)
    }
    fn sync_timed(&mut self, _: u64) -> u64 {
        self.tick += self.changed as u64;
        self.effect(6).unwrap();
        45
    }
    fn withdraw_if_paused(&mut self) -> Result<(), Refusal> {
        self.effect(8)
    }
    fn deliver(&mut self) {
        self.effect(9).unwrap();
    }
}
include!("steps.rs");
pub fn record(w: &mut impl Write) {
    for flags in 0..128u32 {
        let bit = |n: u32| flags & (1u32 << n) != 0;
        for fail in [0, 1, 2, 3, 5, 7, 8] {
            if fail != 0 && flags != 20 && flags != 28 && flags != 92 && flags != 2 {
                continue;
            }
            let mut d = Driver {
                staged: bit(0),
                arriving: bit(1),
                arrive: Some((|s| s.effect(1),)),
                taped: Some((|s, n| {
                    s.tick += (s.changed && n != 0) as u64;
                    s.effect(5)
                },)),
                clock: MockClock(true),
                nudged: true,
                fail,
                changed: bit(4),
                keep: bit(5),
                ..Driver::default()
            };
            if !bit(3) {
                d.taped = None;
            }
            let n = if bit(2) { 3 } else { 0 };
            let r = if bit(6) {
                d.advance_by_timed(n).map(drop)
            } else {
                d.advance_by(n)
            };
            writeln!(
                w,
                "advance {flags} {fail} {} {} {} {}",
                d.history,
                r.err().unwrap_or(0),
                d.nudged as u32,
                d.clock.0 as u32
            )
            .unwrap();
        }
    }
}

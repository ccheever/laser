use std::{cell::RefCell, time::Duration};
const MAX_LOAD: f64 = 40.;
#[derive(Default)]
struct Set {
    load: [f64; 3],
    elapsed: u64,
    clock: u64,
    zero: bool,
    hot: u32,
    reads: u32,
    seed: u64,
    events: Vec<[u64; 7]>,
    output: Vec<u64>,
    executor: u64,
}
thread_local! {static LOG:RefCell<Set>=RefCell::default();}
fn event(op: u64, device: u64, frames: u64, again: u64, values: [u64; 3]) {
    LOG.with_borrow_mut(|s| {
        s.events
            .push([op, device, frames, again, values[0], values[1], values[2]])
    });
}
fn load() -> [f64; 3] {
    let x = LOG.with_borrow_mut(|s| {
        let x = s.load[0];
        s.load.rotate_left(1);
        x
    });
    event(2, 0, 0, 0, [x.to_bits(), 0, 0]);
    [x, 0., 0.]
}
fn sleep(t: Duration) {
    event(3, 0, t.as_secs(), 0, [0; 3])
}
fn thermal_status() -> u32 {
    let x = LOG.with_borrow_mut(|s| {
        s.reads += 1;
        if s.reads == s.hot { 2 } else { 1 }
    });
    event(1, 0, 0, 0, [x, 0, 0]);
    x as _
}
fn triple(v: [f64; 3], digits: u32) -> String {
    if digits == 5 {
        LOG.with_borrow_mut(|s| s.output.extend(v.map(f64::to_bits)))
    }
    String::new()
}
trait Device {
    fn id(&self) -> u64;
}
impl Device for u64 {
    fn id(&self) -> u64 {
        *self
    }
}
struct Frame;
mod blocks {
    use super::*;
    pub fn block(d: &mut dyn Device, _: &Frame, n: u64, serial: &mut u64) -> [f64; 3] {
        *serial += n;
        if n != 1 {
            event(4, d.id(), n, 0, [0; 3]);
        }
        LOG.with_borrow_mut(|s| s.executor = d.id());
        [0.; 3]
    }
    pub fn drain(d: &mut dyn Device, _: &mut u64) {
        LOG.with_borrow(|s| assert_eq!(s.executor, d.id()))
    }
    include!("spread.in");
}
fn clocks() {}
mod ffi {
    pub fn thread_cpu_ns() -> u64 {
        super::LOG.with_borrow_mut(|s| {
            let before = s.clock;
            s.clock = s.elapsed;
            before
        })
    }
}
mod processor {
    use super::*;
    pub struct Sources;
    pub const EXECUTORS: [&str; 2] = ["vulkan", "wgpu"];
    #[derive(Default)]
    pub struct Attempt;
    impl Attempt {
        pub fn say(&mut self, _: String) {}
    }
    impl Sources {
        pub fn begin(&self) -> Reading {
            Reading(0, 0)
        }
        pub fn uncounted(&self) {}
    }
    pub struct Reading(u64, u64);
    impl Reading {
        pub fn frame(&mut self, _: [f64; 3]) {
            self.0 += 1;
        }
        pub fn again(&mut self) {
            self.1 += 1;
        }
        pub fn end(self) -> Self {
            self
        }
        pub fn drained(mut self) -> Block {
            let (device, n) = LOG.with_borrow_mut(|s| {
                s.seed = s.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                (
                    s.executor,
                    if s.zero {
                        0
                    } else {
                        1 + (s.seed >> 32) % 10000
                    },
                )
            });
            let times = [n as f64 / 4., n as f64 / 3., n as f64 / 12.];
            let counts = [n, 300, 200];
            let vals = if LOG.with_borrow(|s| s.reads == 0) {
                counts
            } else {
                times.map(f64::to_bits)
            };
            event(5, device, self.0, self.1 / self.0, vals);
            self.0 = 0;
            Block {
                times,
                counted: [counts],
            }
        }
    }
    impl Drop for Reading {
        fn drop(&mut self) {
            if self.0 == 0 && self.1 >= 10000 {
                let elapsed = LOG.with_borrow(|s| s.elapsed);
                event(6, 0, self.1, 0, [elapsed, 0, 0]);
            }
        }
    }
    pub struct Block {
        pub times: [f64; 3],
        pub counted: [[u64; 3]; 1],
    }
    impl Block {
        pub fn row(&self, _: &str, _: usize) -> String {
            String::new()
        }
    }
    pub fn counted_row(_: &str, _: [&[Block]; 2], _: ()) -> String {
        String::new()
    }
    pub fn summary(_: &str, _: &[Block]) -> String {
        String::new()
    }
    pub fn sampling_row(_: &str, read: [&Vec<[u64; 3]>; 2], _: (u64, u64), nanos: f64) -> String {
        LOG.with_borrow_mut(|s| {
            s.output.push(nanos.to_bits());
            for r in read {
                s.output.extend(r.iter().flatten());
            }
        });
        String::new()
    }
}
include!("sets.in");
fn main() {
    for seed in 0..17 {
        let process = seed % 3;
        let mut s = Set {
            seed: seed as u64,
            zero: seed == 10,
            elapsed: match seed {
                11 => 0,
                12 => (1 << 63) - 1,
                13 => 1 << 63,
                14 => (1 << 63) + 1025,
                15 => u64::MAX,
                16 => (1 << 63) + 1024,
                _ => 99901,
            },
            load: [40., 40., 40.],
            ..Default::default()
        };
        match seed {
            2 => s.load = [41., 40., 40.],
            3 => s.load = [41., 41., 40.],
            4 => s.hot = 1,
            5 => s.hot = 15,
            6 => s.hot = 26,
            7 => s.load = [40., 41., 0.],
            _ => (),
        }
        LOG.set(s);
        let mut cpu = Cpu {
            sources: &processor::Sources,
            process,
            attempt: Default::default(),
        };
        let mut ds: [&mut dyn Device; 2] = [&mut 0u64, &mut 1u64];
        let kind = if seed == 9 || seed > 10 { 2 } else { seed % 2 };
        let mut serial = 0;
        let status = if kind == 2 {
            sampling(&mut cpu, ds[0], &mut serial, &Frame);
            0
        } else if timed(
            &mut cpu,
            &mut ds,
            &mut serial,
            ("steady", Frame),
            (kind == 1).then_some(7),
        )
        .is_err()
        {
            77
        } else {
            0
        };
        LOG.with_borrow(|s| println!("[{process},{kind},{status},{:?},{:?}]", s.events, s.output));
    }
}

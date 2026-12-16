use std::hint::black_box;
use std::time::Instant;
mod abi { include!("abi/replay.rs"); }
include!("resolve.rs");

fn pair(name: &str, n: usize, mut rust: impl FnMut() -> u64, mut k: impl FnMut() -> u64) {
    assert_eq!(rust(), k());
    let time = |f: &mut dyn FnMut() -> u64| {
        let start = Instant::now();
        for _ in 0..n { black_box(f()); }
        start.elapsed().as_nanos()
    };
    for i in 0..11 {
        let (r, l) = if i % 2 == 0 {
            (time(&mut rust), time(&mut k))
        } else {
            let t = time(&mut k);
            (time(&mut rust), t)
        };
        println!("{name},{i},{n},{r},{l},{}", time(&mut rust));
    }
}

fn main() {
    println!("workload,pair,calls,rust_ns,k_ns,control_ns");
    let loc = Locations(["old","new"]);
    pair("location",100000,|| {
        let row = black_box([None,Some(1u64)]);
        let got = loc.resolve(row,black_box(true)).unwrap().unwrap();
        black_box(got).1 + 1
    },|| abi::lo_replay_resolve(black_box(false), black_box(true), black_box(true)).unwrap() as u64);
    serial();
}

mod schedule { include!("jobs.rs"); }
mod original {
    use super::{schedule, Work};
    include!("stock.rs");
}
mod integrated {
    use super::Work;
    type Run = (usize, f64, f64);
    const WORKERS: usize = 18;
    include!("packet.rs");
    include!("simulate.rs");
}

#[derive(Default)]
struct Work {
    replay_workers: Option<usize>,
    seed_replay_scans: bool,
    counts: std::cell::Cell<u64>,
}

struct Counts { replay_admission_visits: u64 }

impl Work {
    fn add(&self, f: impl FnOnce(&mut Counts)) {
        let mut c = Counts { replay_admission_visits: 0 };
        f(&mut c);
        self.counts.set(c.replay_admission_visits);
    }
}

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
static BYTES: AtomicUsize = AtomicUsize::new(0);
struct Meter;
#[global_allocator]
static METER: Meter = Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        BYTES.fetch_add(l.size(), Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { System.dealloc(p, l); }
}

fn serial() {
    let real = 63;
    let mut jobs = vec![schedule::Job {
        exclusive: vec!["fixture".into()], after: vec![real], ..Default::default()
    }; real];
    jobs.push(schedule::Job::default());
    let seconds = vec![1.0; real+1];
    let early = vec![true; real+1];
    let rust = || {
        let mut trace = Vec::with_capacity(real+1);
        let work = Work::default();
        let end = original::simulate(black_box(&jobs), &seconds, &early, &work, |r| trace.push(r)).unwrap();
        (trace, end.to_bits(), work.counts.get())
    };
    let k = || {
        let mut trace = Vec::with_capacity(real+1);
        let work = Work::default();
        let end = integrated::simulate(black_box(&jobs), &seconds, &early, &work, |r| trace.push(r)).unwrap();
        (trace, end.to_bits(), work.counts.get())
    };
    BYTES.store(0, Relaxed);
    let wanted = rust();
    let rbytes = BYTES.swap(0, Relaxed);
    let answer = k();
    let kbytes = BYTES.swap(0, Relaxed);
    assert_eq!(wanted, answer);
    eprintln!("# serial64 requested heap bytes rust={rbytes} k_with_adapter={kbytes}");
    pair("serial64",50,|| black_box(rust()).1,|| black_box(k()).1);
}

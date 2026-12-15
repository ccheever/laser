//! Release comparison. Use the private Rust scheduler verbatim as well as linking the pin.
#![allow(dead_code, unused_imports)]
use exact_loop::units;
use schedule::Job;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;
use units::Unit;

#[path = "../src/hourly/schedule.rs"]
mod schedule;
include!("pack.rs");
include!("admission.rs");

struct Counting;
static ALLOCS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        System.dealloc(p, layout);
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

struct Workload {
    jobs: Vec<Job>,
    pending: Vec<usize>,
    active: Vec<usize>,
}

struct Prepared {
    data: Packet,
    pending: Vec<u32>,
    active: Vec<u32>,
}

impl Workload {
    fn prepare(&self) -> Prepared {
        Prepared {
            data: Packet::jobs(&self.jobs),
            pending: ids(&self.pending),
            active: ids(&self.active),
        }
    }

    fn reference(&self, credit: u64) -> (u32, [u64; 3]) {
        let mut used = 0;
        let choice = schedule::next_counted(&self.jobs, &self.pending, &self.active, false, || {
            used += 1;
            used <= credit
        });
        (
            choice.map(index).unwrap_or(u32::MAX),
            [used, credit.saturating_sub(used), (used > credit) as u64],
        )
    }
}

impl Prepared {
    fn port(&self, credit: u64) -> (u32, [u64; 3]) {
        let mut progress = [0; 3];
        let choice = ffi::lo_schedule_next(
            &self.data.words,
            &self.data.names,
            self.data.text.as_bytes(),
            &self.pending,
            &self.active,
            credit,
            false,
            false,
            &mut progress,
        )
        .unwrap();
        (choice, progress)
    }
}

fn measure(mut scan: impl FnMut() -> (u32, [u64; 3])) -> (u128, u64, u64, u64) {
    let calls = ALLOCS.load(Relaxed);
    let bytes = BYTES.load(Relaxed);
    let mut checksum = 0u64;
    let start = Instant::now();
    for _ in 0..4000 {
        let (choice, state) = black_box(scan());
        checksum = checksum.wrapping_add(u64::from(choice) ^ state[0] ^ state[1] ^ state[2]);
    }
    (
        start.elapsed().as_nanos(),
        ALLOCS.load(Relaxed) - calls,
        BYTES.load(Relaxed) - bytes,
        checksum,
    )
}

fn bench() {
    let resources = [
        "browser",
        "simulator",
        "build-directory",
        "early-target",
        "cache:α",
        "cache:β",
        "cache:γ",
        "cache:δ",
        "cache:ε",
        "cache:ζ",
    ];
    let work = Workload {
        jobs: (0..32)
            .map(|i| Job {
                seconds: ((i * 13) % 31) as f64,
                exclusive: vec![resources[i % resources.len()].into()],
                reads: vec![resources[(i + 2) % resources.len()].into()],
                publishes: i % 7 == 0,
                ..Job::default()
            })
            .collect(),
        active: (0..4).collect(),
        pending: (4..32).collect(),
    };
    let p = work.prepare();
    let credit = 28;
    let expected = work.reference(credit);
    assert_ne!(expected.0, u32::MAX);
    assert_eq!(expected, p.port(credit));
    println!("pair,rust_ns,repeat_ns,k_ns,pack_k_ns,rust_calls,rust_bytes,k_calls,k_bytes,pack_k_calls,pack_k_bytes,checksum");
    let rust = || measure(|| black_box(&work).reference(black_box(credit)));
    let port = || measure(|| black_box(&p).port(black_box(credit)));
    let full = || measure(|| black_box(&work).prepare().port(black_box(credit)));
    for round in 0..12 {
        let (r, k, f, repeat) = if round % 2 == 0 {
            (rust(), port(), full(), rust())
        } else {
            let (repeat, f, k, r) = (rust(), full(), port(), rust());
            (r, k, f, repeat)
        };
        assert_eq!([r.3; 3], [k.3, f.3, repeat.3]);
        if round != 0 {
            println!(
                "{round},{},{},{},{},{},{},{},{},{},{},{}",
                r.0, repeat.0, k.0, f.0, r.1, r.2, k.1, k.2, f.1, f.2, r.3
            );
        }
    }
}

fn compare() {
    let mut seed = 0x48216bcdfu64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed ^ (seed >> 31)
    };
    let mut jobs = vec![Job::default(); 4];
    let mut producer = Unit::default();
    let mut consumer = Unit::default();
    let mut count = 0;
    for iteration in 0..1_000_000 {
        let parts = [
            "simulator",
            "browser",
            "early-target",
            "checkout",
            "cache:",
            "é",
            "a\0",
            "🚲",
            "",
            "simulato",
            "r",
            "-",
            "X",
            "/",
            "bb",
        ];
        let mut name = String::new();
        for _ in 0..(1 + draw() % 5) {
            name.push_str(parts[draw() as usize % parts.len()]);
        }
        let salt = draw();
        if iteration % 5 == 0 {
            name = parts[iteration / 5 % 4].into();
        }
        for (i, j) in jobs.iter_mut().enumerate() {
            j.seconds = f64::from_bits(draw());
            j.quiet = draw() % 19 == 0;
            j.publishes = draw() % 3 == 0;
            j.pools.simulator = (salt >> 5) as usize % 5;
            j.pools.browser = (salt >> 9) as usize % 5;
            j.pools.early_target = (salt >> 12) as usize % 5;
            j.simulator_slots = if iteration % 109 == 0 {
                usize::MAX
            } else {
                draw() as usize % 4
            };
            j.exclusive.clear();
            j.reads.clear();
            if draw() % 2 == 0 || i == 0 {
                j.exclusive.push(name.clone());
            }
            if draw() % 3 == 0 {
                j.reads.push(name.clone());
            }
        }
        let w = Workload {
            jobs,
            active: vec![0],
            pending: vec![2, 3, 1],
        };
        let credit = draw() % 5;
        let p = w.prepare();
        let data = &p.data;
        let j = &w.jobs[0];
        let mut result = [0];
        let limited = ffi::lo_schedule_limit(
            j.pools.simulator as u64,
            j.pools.browser as u64,
            j.pools.early_target as u64,
            name.as_bytes(),
            &mut result,
        )
        .unwrap();
        let limit = limited.then_some(result[0] as usize);
        let owns = ffi::lo_schedule_reserved(
            &data.words,
            &data.names,
            data.text.as_bytes(),
            0,
            &mut result,
        )
        .unwrap();
        let reserved = owns.then_some(result[0] as usize);
        let slots = ffi::lo_schedule_slots(j.simulator_slots as u64, name.as_bytes()).unwrap();
        let probes = ffi::lo_schedule_probes(
            &data.words,
            &data.names,
            data.text.as_bytes(),
            3,
            &p.active,
            false,
        )
        .unwrap();
        let packet = || {
            format!(
                "iteration={iteration} text={:?} jobs={:?} names={:?} credit={credit}",
                data.text, data.words, data.names
            )
        };
        assert_eq!(limit, j.pools.limit(&name), "{}", packet());
        assert_eq!(reserved, j.reserved_simulator_slots(), "{}", packet());
        assert_eq!(slots as usize, j.slots(&name), "{}", packet());
        assert_eq!(probes, w.reference(u64::MAX).1[0], "{}", packet());
        assert_eq!(p.port(credit), w.reference(credit), "{}", packet());
        producer.publishes = Some(name.clone());
        consumer.prebuilt = vec![name];
        let rows = [Some(&consumer), None, Some(&producer)];
        let pub_data = Packet::publications(rows.into_iter());
        let mut edges = [0];
        let result = ffi::lo_schedule_dependencies(
            &pub_data.words,
            &pub_data.names,
            pub_data.text.as_bytes(),
            &mut edges,
        )
        .unwrap();
        let stock = schedule::publisher_dependencies(rows.into_iter());
        assert_eq!(result, 1, "{}", packet());
        assert_eq!(edges[0] as usize, stock[0][0], "{}", packet());
        jobs = w.jobs;
        count += 1;
    }
    println!("{count}");
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        bench()
    } else {
        compare()
    }
}

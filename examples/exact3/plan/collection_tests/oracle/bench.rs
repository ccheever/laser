//! K against Rust on three named collection workloads, in one binary.
//!
//! usage: bench REPS ROUNDS, in the directory bench.py wrote. C1 opens
//! the notes envelope with CollectionPlan::decode. C2 encodes the plan
//! and declaration that decode yields. C3 opens the served-extended
//! envelope with decode_extended. Rounds alternate the order of K and
//! Rust; a second K run per round is the A/A noise control. A counting
//! allocator reports Rust's allocations per operation; K reports its
//! arena element counts.
include!(env!("BENCH_BINDINGS"));
use exact_plan::collection::{Admission, CollectionPlan};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct Counting;
static CALLS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size(), Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
}
#[global_allocator]
static A: Counting = Counting;

struct Buffers {
    normalized: Vec<u8>,
    body: Vec<u8>,
    scratch: Vec<u32>,
    map: Vec<u64>,
    footprint: [u64; 8],
}

fn opened(p: &CollectionPlan) -> u32 {
    let d = p.declaration();
    (d.sites.len() as u32).wrapping_add(u32::from(d.served.is_some())).wrapping_add(1)
}

fn rust(w: &str, data: &[u8], reps: u32) -> u32 {
    let mut s = 0u32;
    match w {
        "C1" => {
            for _ in 0..reps {
                s = s.wrapping_add(opened(&CollectionPlan::decode(black_box(data), Admission::Open).unwrap()));
            }
        }
        "C2" => {
            let p = CollectionPlan::decode(data, Admission::Open).unwrap();
            let decls = std::slice::from_ref(p.declaration());
            for _ in 0..reps {
                s = s.wrapping_add(CollectionPlan::encode(black_box(p.plan()), black_box(decls)).unwrap().len() as u32);
            }
        }
        _ => {
            for _ in 0..reps {
                s = s.wrapping_add(opened(&CollectionPlan::decode_extended(black_box(data), Admission::Open).unwrap()));
            }
        }
    }
    s
}

fn k(w: &str, data: &[u8], reps: u32, b: &mut Buffers) -> u32 {
    match w {
        "C1" => ffi::plan_ctest_bench_decode(black_box(data), 1, reps, &mut b.normalized, &mut b.scratch, &mut b.map, &mut b.footprint),
        "C2" => ffi::plan_ctest_bench_encode(black_box(data), reps, &mut b.normalized, &mut b.body, &mut b.scratch, &mut b.map, &mut b.footprint),
        _ => ffi::plan_ctest_bench_decode(black_box(data), 3, reps, &mut b.normalized, &mut b.scratch, &mut b.map, &mut b.footprint),
    }
    .unwrap()
}

fn median(v: &mut Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn main() {
    let reps: u32 = std::env::args().nth(1).map_or(2000, |s| s.parse().unwrap());
    let rounds: usize = std::env::args().nth(2).map_or(11, |s| s.parse().unwrap());
    let mut b = Buffers { normalized: vec![0; 1 << 16], body: vec![0; 1 << 16], scratch: vec![0; 1 << 14], map: vec![0; 1 << 13], footprint: [0; 8] };
    for w in ["C1", "C2", "C3"] {
        let data = std::fs::read(format!("{w}.bin")).unwrap();
        let a = k(w, &data, 10, &mut b);
        let (calls, bytes) = (CALLS.load(Relaxed), BYTES.load(Relaxed));
        let r = rust(w, &data, 10);
        let (calls, bytes) = (CALLS.load(Relaxed) - calls, BYTES.load(Relaxed) - bytes);
        assert_eq!(a, r, "{w}: checksums differ");
        println!("alloc {w} input_bytes={} rust_allocs_per_op={} rust_bytes_per_op={} k_arena_elements={:?}", data.len(), calls / 10, bytes / 10, b.footprint);
        let mut time = |f: &mut dyn FnMut() -> u32| {
            let t = Instant::now();
            black_box(f());
            t.elapsed().as_nanos() as f64 / reps as f64
        };
        let (mut ks, mut rs, mut ratio, mut aa) = (vec![], vec![], vec![], vec![]);
        for round in 0..rounds {
            let (kt, rt);
            if round % 2 == 0 {
                kt = time(&mut || k(w, &data, reps, &mut b));
                rt = time(&mut || rust(w, &data, reps));
            } else {
                rt = time(&mut || rust(w, &data, reps));
                kt = time(&mut || k(w, &data, reps, &mut b));
            }
            let k2 = time(&mut || k(w, &data, reps, &mut b));
            ks.push(kt);
            rs.push(rt);
            ratio.push(kt / rt);
            aa.push(k2 / kt);
            println!("raw {w} round={round} k_ns={kt:.0} rust_ns={rt:.0} k_again_ns={k2:.0}");
        }
        let (rmin, rmax) = (ratio.iter().cloned().fold(f64::MAX, f64::min), ratio.iter().cloned().fold(0.0, f64::max));
        let (amin, amax) = (aa.iter().cloned().fold(f64::MAX, f64::min), aa.iter().cloned().fold(0.0, f64::max));
        println!("{w} reps={reps} K median {:.0} ns  Rust median {:.0} ns  K/Rust median {:.3} [{rmin:.3}, {rmax:.3}]  A/A [{amin:.3}, {amax:.3}]",
                 median(&mut ks), median(&mut rs), median(&mut ratio));
    }
}

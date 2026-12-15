//! K against Rust on three named workloads, in one binary.
//!
//! usage: bench REPS ROUNDS, in the directory bench.py wrote. W1
//! classifies the account fixture's plan (needs_account_classification
//! and resource_sources). W2 opens its account frame with decode_account
//! and CollectionPlan::decode. W3 opens the items paged frame (body
//! cursor). Rounds alternate the order of K and Rust; a second K run per
//! round is the A/A noise control. A counting allocator reports Rust's
//! allocations per operation; K reports its arena element counts.
include!(env!("BENCH_BINDINGS"));
use exact_plan::collection::{Admission, CollectionPlan};
use exact_plan::Plan;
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
    scratch: Vec<u32>,
    map: Vec<u64>,
    footprint: [u64; 9],
}

fn rust(w: &str, data: &[u8], reps: u32) -> u32 {
    let mut s = 0u32;
    match w {
        "W1" => {
            let plan = Plan::decode(data).unwrap();
            for _ in 0..reps {
                let p = black_box(&plan);
                s = s.wrapping_add(u32::from(p.needs_account_classification()));
                s = s.wrapping_add(p.resource_sources().len() as u32);
            }
        }
        "W2" => {
            for _ in 0..reps {
                let (plan, p) = CollectionPlan::decode_account(black_box(data), Admission::Open, CollectionPlan::decode).unwrap();
                let policy = u32::from(p != exact_plan::collection::AccountPartition::keep_sealed());
                s = s.wrapping_add(policy + 1).wrapping_add(plan.declaration().sites.len() as u32);
            }
        }
        _ => {
            for _ in 0..reps {
                let (plan, p) = CollectionPlan::decode_paged(black_box(data), Admission::Open).unwrap();
                s = s.wrapping_add(p.max_pages as u32).wrapping_add(plan.declaration().sites.len() as u32);
            }
        }
    }
    s
}

fn k(w: &str, data: &[u8], reps: u32, b: &mut Buffers) -> u32 {
    if w == "W1" {
        return ffi::plan_account_bench_classify(black_box(data), reps).unwrap();
    }
    ffi::plan_account_bench_decode(black_box(data), w == "W3", reps, &mut b.normalized, &mut b.scratch, &mut b.map, &mut b.footprint).unwrap()
}

fn median(v: &mut Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn main() {
    let reps: u32 = std::env::args().nth(1).map_or(2000, |s| s.parse().unwrap());
    let rounds: usize = std::env::args().nth(2).map_or(11, |s| s.parse().unwrap());
    let mut b = Buffers { normalized: vec![0; 1 << 16], scratch: vec![0; 1 << 14], map: vec![0; 1 << 13], footprint: [0; 9] };
    for w in ["W1", "W2", "W3"] {
        let data = std::fs::read(format!("{w}.bin")).unwrap();
        let a = k(w, &data, 10, &mut b);
        let (calls, bytes) = (CALLS.load(Relaxed), BYTES.load(Relaxed));
        let r = rust(w, &data, 10);
        let (calls, bytes) = (CALLS.load(Relaxed) - calls, BYTES.load(Relaxed) - bytes);
        assert_eq!(a, r, "{w}: checksums differ");
        println!("alloc {w} rust_allocs_per_op={} rust_bytes_per_op={} k_arena_elements={:?}", calls / 10, bytes / 10, b.footprint);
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

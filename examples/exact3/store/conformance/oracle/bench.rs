use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    sync::atomic::{AtomicU64, Ordering::Relaxed},
    time::Instant,
};

struct Meter;
static BYTES: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static ALLOC: Meter = Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        BYTES.fetch_add(l.size() as u64, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}

fn measure(k: bool) -> (u128, u64, u64) {
    BYTES.store(0, Relaxed);
    let start = Instant::now();
    let result = work(black_box(k));
    (start.elapsed().as_nanos(), BYTES.load(Relaxed), result)
}

fn main() {
    let a = measure(false);
    let b = measure(true);
    assert_eq!(a.2, b.2);
    println!("pair,rust_ns,k_ns,rust_allocated_bytes,k_allocated_bytes,checksum");
    for i in 0..9 {
        let first = measure(i % 2 == 1);
        let last = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 {
            (first, last)
        } else {
            (last, first)
        };
        assert_eq!(r.2, k.2);
        println!("{i},{},{},{},{},{}", r.0, k.0, r.1, k.1, k.2);
    }
}
fn work(k: bool) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    let mut hash = |v: &[u8]| {
        for &b in v {
            h = (h ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
    };
    for seed in 0..32 {
        let mut v = vec![0; 112000];
        if k {
            let mut keys = vec![0; 4096];
            let mut state = [0];
            assert!(sc_k::sc_init(seed, &mut keys, &mut state).unwrap());
            for step in 0..400 {
                let n = sc_k::sc_next(&keys, &mut state, step, 8, &mut v).unwrap();
                hash(&v[..n as usize]);
            }
        } else {
            let mut g = Generator::new(seed);
            for step in 0..400 {
                encode(g.next(step), &mut v);
                hash(&v);
            }
        }
    }
    h
}

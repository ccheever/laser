#[path = "physics_baseline.rs"]
mod physics;
#[allow(dead_code, unused_imports)]
mod k {
    include!("abi/history.rs");
}

use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

struct Count;
static BYTES: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static COUNT: Count = Count;
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
}

fn batch(k: bool) -> (u64, u128, u64) {
    let before = BYTES.load(Relaxed);
    let at = Instant::now();
    let mut digest = 0u64;
    for i in 0..128 {
        let n = black_box(i % 64);
        let x = if k { k::gc_physics_baseline(n).unwrap() } else { physics::run(n) };
        digest = digest.wrapping_mul(37) ^ x;
    }
    let elapsed = at.elapsed().as_nanos();
    let traffic = BYTES.load(Relaxed) - before;
    (digest, elapsed, traffic)
}

fn main() {
    println!("pair,rust_ns,k_ns,control_rust_ns,rust_heap_bytes,k_rust_heap_bytes");
    for i in 0..10 {
        let a = batch(i % 2 == 0);
        let b = batch(i % 2 != 0);
        let c = batch(false);
        let (r, k) = if i % 2 == 0 { (b, a) } else { (a, b) };
        assert_eq!(r.0, k.0);
        assert_eq!(r.0, c.0);
        if i > 0 {
            println!("{i},{},{},{},{},{}", r.1, k.1, c.1, r.2, k.2);
        }
    }
}

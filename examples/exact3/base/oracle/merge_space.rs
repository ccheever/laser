// rustc --edition=2024 -O oracle/merge_space.rs -o $WORK/merge-space
// Measure allocations only inside the same 65,536-index Rust sort.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
struct Measure;
#[global_allocator]
static SYSTEM: Measure = Measure;
static ENABLED: AtomicBool = AtomicBool::new(false);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Measure {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if ENABLED.load(Relaxed) && !p.is_null() {
            PEAK.fetch_max(
                LIVE.fetch_add(layout.size(), Relaxed) + layout.size(),
                Relaxed,
            );
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        if ENABLED.load(Relaxed) {
            LIVE.fetch_sub(layout.size(), Relaxed);
        }
        unsafe { System.dealloc(p, layout) }
    }
}
include!("seed.rs");
fn main() {
    let mut g = Seed(0x4003_ee0c);
    for trial in 0..1004 {
        let n = if trial < 1000 { trial % 397 } else { 100_003 };
        for _ in 0..n + 4 {
            g.next();
        }
    }
    let keys: Vec<_> = (0..65536).map(|_| g.next() % 4096).collect();
    let mut q: Vec<u32> = (0..65536).collect();
    ENABLED.store(true, Relaxed);
    q.sort_by(|&i, &j| keys[i as usize].cmp(&keys[j as usize]));
    ENABLED.store(false, Relaxed);
    assert!(
        q.windows(2)
            .all(|w| (keys[w[0] as usize], w[0]) < (keys[w[1] as usize], w[1]))
    );
    assert_eq!(LIVE.load(Relaxed), 0);
    println!(
        "Input {} permutation {} temporary heap {}",
        size_of_val(&keys[..]),
        size_of_val(&q[..]),
        PEAK.load(Relaxed)
    );
}

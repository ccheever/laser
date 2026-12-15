// Single-threaded benchmark only. Count requested heap bytes relative
// to the live allocations at entry, with no logging in the allocator.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counter;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

#[global_allocator]
static ALLOC: Counter = Counter;

// SAFETY: Each operation delegates directly to System with its original
// arguments. Accounting never allocates and uses wrapping arithmetic.
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            PEAK.fetch_max(
                LIVE.fetch_add(layout.size(), Relaxed)
                    .wrapping_add(layout.size()),
                Relaxed,
            );
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, layout, size) };
        if !q.is_null() {
            LIVE.fetch_sub(layout.size(), Relaxed);
            PEAK.fetch_max(LIVE.fetch_add(size, Relaxed).wrapping_add(size), Relaxed);
        }
        q
    }
}
pub fn peak(call: impl FnOnce() -> u32) -> usize {
    let before = LIVE.load(Relaxed);
    PEAK.store(before, Relaxed);
    std::hint::black_box(call());
    assert_eq!(LIVE.load(Relaxed), before);
    PEAK.load(Relaxed) - before
}

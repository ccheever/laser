// Run separately from timing. Track live requested bytes above the
// pre-call baseline, including the published vector until its drop.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
pub struct Meter;
#[global_allocator]
static A: Meter = Meter;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static HIGH: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = System.alloc(l);
        if !p.is_null() {
            HIGH.fetch_max(LIVE.fetch_add(l.size(), Relaxed) + l.size(), Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Relaxed);
        System.dealloc(p, l);
    }
}
pub fn peak(f: impl FnOnce()) -> usize {
    let base = LIVE.load(Relaxed);
    HIGH.store(base, Relaxed);
    f();
    assert_eq!(base, LIVE.load(Relaxed));
    HIGH.load(Relaxed) - base
}

#[no_mangle]
extern "C" fn te_track_alloc(size: usize) {
    HIGH.fetch_max(LIVE.fetch_add(size, Relaxed) + size, Relaxed);
}
#[no_mangle]
extern "C" fn te_track_free(size: usize) {
    assert!(LIVE.fetch_sub(size, Relaxed) >= size);
}

// Separate instrumented executable. Track requested live heap, excluding
// allocator metadata and stack. The digest kernel is a slice-only build.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);

struct Meter;
#[global_allocator]
static METER: Meter = Meter;

unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = System.alloc(layout);
        if !ptr.is_null() {
            CALLS.fetch_add(1, Relaxed);
            let current = LIVE.fetch_add(layout.size(), Relaxed) + layout.size();
            PEAK.fetch_max(current, Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        System.dealloc(ptr, layout);
    }

    unsafe fn realloc(&self, ptr: *mut u8, old: Layout, n: usize) -> *mut u8 {
        let next = System.realloc(ptr, old, n);
        if !next.is_null() {
            LIVE.fetch_sub(old.size(), Relaxed);
            CALLS.fetch_add(1, Relaxed);
            PEAK.fetch_max(LIVE.fetch_add(n, Relaxed) + n, Relaxed);
        }
        next
    }
}

pub fn measure(label: &str, f: impl FnOnce()) {
    let initial = LIVE.load(Relaxed);
    PEAK.store(initial, Relaxed);
    CALLS.store(0, Relaxed);
    f();
    let peak = PEAK.load(Relaxed) - initial;
    let calls = CALLS.load(Relaxed);
    assert_eq!(LIVE.load(Relaxed), initial);
    println!("{label} peak_requested={peak} allocations_and_reallocations={calls} retained=0");
}

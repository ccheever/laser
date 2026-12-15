// Isolated single-threaded measurement. Counting is absent from the timed builds.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
struct Meter;
static BYTES: AtomicU64 = AtomicU64::new(0);
static CALLS: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static ALLOCATOR: Meter = Meter;
// SAFETY: forward the exact layout, size and pointer unchanged to System.
// The counters neither allocate nor inspect the regions.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        BYTES.fetch_add(l.size() as u64, Relaxed);
        CALLS.fetch_add(1, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        BYTES.fetch_add(n as u64, Relaxed);
        CALLS.fetch_add(1, Relaxed);
        unsafe { System.realloc(p, l, n) }
    }
}
fn main() {
    println!("arm,alloc_or_realloc,requested_bytes");
    for (i, name) in ["rust", "k", "shipping_with_paths", "k_with_paths"]
        .into_iter()
        .enumerate()
    {
        black_box(measure(i as u32, 1));
        BYTES.store(0, Relaxed);
        CALLS.store(0, Relaxed);
        black_box(measure(i as u32, 1));
        println!("{name},{},{}", CALLS.load(Relaxed), BYTES.load(Relaxed));
    }
}

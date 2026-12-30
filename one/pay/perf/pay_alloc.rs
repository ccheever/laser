// Separate untimed global-allocation instrumentation for the ordinary Rust readers.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
static COUNTERS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];
unsafe extern "C" { fn malloc_size(p: *const u8) -> usize; }
struct Count;
#[global_allocator]
static ALLOCATOR: Count = Count;
fn add(p: *mut u8) {
    if !p.is_null() {
        let live = COUNTERS[3].fetch_add(unsafe { malloc_size(p) } as u64, Relaxed) + unsafe { malloc_size(p) } as u64;
        COUNTERS[4].fetch_max(live, Relaxed);
    }
}
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p=unsafe { System.alloc(l) };COUNTERS[0].fetch_add(1,Relaxed);COUNTERS[5].fetch_add(l.size() as u64,Relaxed);add(p);p
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p=unsafe { System.alloc_zeroed(l) };COUNTERS[0].fetch_add(1,Relaxed);COUNTERS[5].fetch_add(l.size() as u64,Relaxed);add(p);p
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let old=unsafe { malloc_size(p) };let q=unsafe { System.realloc(p,l,n) };
        COUNTERS[1].fetch_add(1,Relaxed);COUNTERS[5].fetch_add(n as u64,Relaxed);
        if !q.is_null() { COUNTERS[3].fetch_sub(old as u64,Relaxed);add(q); }q
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        COUNTERS[3].fetch_sub(unsafe { malloc_size(p) } as u64,Relaxed);COUNTERS[2].fetch_add(1,Relaxed);unsafe { System.dealloc(p,l); }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn pay_reset() { let live=COUNTERS[3].load(Relaxed);for c in &COUNTERS { c.store(0,Relaxed); }COUNTERS[3].store(live,Relaxed);COUNTERS[4].store(live,Relaxed); }
#[unsafe(no_mangle)]
pub extern "C" fn pay_counter(i:u32)->u64 { COUNTERS.get(i as usize).map_or(0,|c|c.load(Relaxed)) }

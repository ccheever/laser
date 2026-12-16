#[cfg(measure_heap)]
mod heap {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    struct Meter;
    #[global_allocator]
    static ALLOC: Meter = Meter;
    static LIVE: AtomicUsize = AtomicUsize::new(0);
    // Forward layouts and pointers unchanged to System. This binary is
    // separate from both the time measurements and the production adapter.
    unsafe impl GlobalAlloc for Meter {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let ptr = unsafe { System.alloc(layout) };
            if !ptr.is_null() {
                LIVE.fetch_add(layout.size(), Relaxed);
            }
            ptr
        }
        unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
            LIVE.fetch_sub(layout.size(), Relaxed);
            unsafe {
                System.dealloc(p, layout);
            }
        }
    }
    pub fn retained<T>(build: impl FnOnce() -> T) -> usize {
        let before = LIVE.load(Relaxed);
        let obj = std::hint::black_box(build());
        let bytes = LIVE.load(Relaxed) - before;
        drop(obj);
        assert_eq!(LIVE.load(Relaxed), before);
        bytes
    }
}

fn batch<T>(rounds: usize, mut f: impl FnMut() -> T) -> u128 {
    let start = Instant::now();
    for _ in 0..rounds {
        black_box(f());
    }
    start.elapsed().as_nanos()
}

// Measure requested Rust heap bytes in one single-threaded batch. The K
// ABI writes to a caller-supplied stack loan. Rust owns both output Vecs.
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

struct Counter;
static ENABLED: AtomicBool = AtomicBool::new(false);
static CALLS: AtomicUsize = AtomicUsize::new(0);
static TOTAL: AtomicUsize = AtomicUsize::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static HIGH: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static HEAP: Counter = Counter;

fn grow(size: usize) {
    CALLS.fetch_add(1, Relaxed);
    TOTAL.fetch_add(size, Relaxed);
    HIGH.fetch_max(LIVE.fetch_add(size, Relaxed) + size, Relaxed);
}
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = System.alloc(l);
        if !p.is_null() && ENABLED.load(Relaxed) {
            grow(l.size());
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if ENABLED.load(Relaxed) {
            LIVE.fetch_sub(l.size(), Relaxed);
        }
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        let q = System.realloc(p, l, size);
        if !q.is_null() && ENABLED.load(Relaxed) {
            LIVE.fetch_sub(l.size(), Relaxed);
            grow(size);
        }
        q
    }
}
mod k {
    include!("abi/hybrid.rs");
}
include!("conversions.rs");
fn main() {
    let mut buf = [0u8; 256];
    for arm in ["rust", "abi", "adapter"] {
        let mut count = 0;
        for counter in [&CALLS, &TOTAL, &LIVE, &HIGH] {
            counter.store(0, Relaxed);
        }
        ENABLED.store(true, Relaxed);
        for input in INPUTS.iter().cycle().take(200000) {
            let text = black_box(*input);
            count += match arm {
                "rust" => black_box(original(text)).len(),
                "abi" => {
                    let n = k::ah_jni_string(1, text.as_bytes(), &mut buf).unwrap();
                    black_box(&buf[..n as usize]).len() / 2
                }
                _ => black_box(units(text)).len(),
            };
        }
        ENABLED.store(false, Relaxed);
        assert_eq!(count, 1450000);
        assert_eq!(LIVE.load(Relaxed), 0);
        println!(
            "{arm} {count} {} {} {}",
            CALLS.load(Relaxed),
            TOTAL.load(Relaxed),
            HIGH.load(Relaxed)
        );
    }
}

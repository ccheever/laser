// Count allocated bytes (including growth), separately from timing.
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
static BYTES: AtomicUsize = AtomicUsize::new(0);
static COUNT: AtomicUsize = AtomicUsize::new(0);
struct Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        COUNT.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[cfg(meter)]
#[global_allocator]
static HEAP: Meter = Meter;
fn cost<T>(f: &impl Fn() -> T) -> (usize, usize) {
    COUNT.store(0, Relaxed);
    BYTES.store(0, Relaxed);
    black_box(f());
    (COUNT.load(Relaxed), BYTES.load(Relaxed))
}
fn elapsed<T>(n: u32, f: &impl Fn() -> T) -> u128 {
    let start = std::time::Instant::now();
    for _ in 0..n {
        black_box(f());
    }
    start.elapsed().as_nanos()
}
fn compare<T: PartialEq>(name: &str, n: u32, rust: impl Fn() -> T, k: impl Fn() -> T) {
    assert!(rust() == k());
    if cfg!(meter) {
        let r = cost(&rust);
        let l = cost(&k);
        println!("{name} batch={n} heap calls/bytes per invocation rust={r:?} k_adapter={l:?}");
        return;
    }
    println!("{name} rust_ns k_ns rust_control_ns");
    for i in 0..14 {
        let (r, k) = if i % 2 == 0 {
            (elapsed(n, &rust), elapsed(n, &k))
        } else {
            let x = elapsed(n, &k);
            (elapsed(n, &rust), x)
        };
        let ctrl = elapsed(n, &rust);
        if i != 0 {
            println!("{r} {k} {ctrl}");
        }
    }
}

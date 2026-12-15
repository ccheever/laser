// One mixed decimal parse through JavaScript append. The destination is
// preallocated and reused on both sides. Count heap traffic separately.
use std::hint::black_box;
use std::time::Instant;

const INPUTS: [&str; 12] = [
    "0",
    "-0.0",
    "-1.75",
    "0.125",
    "0.1",
    "123456",
    "1.23e-5",
    "1e21",
    "1469358899709795.25",
    "1.7976931348623157e308",
    "5e-324",
    "1.00000000000000011102230246251565404236316680908203125",
];

#[cfg(memory)]
mod heap {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    static LIVE: AtomicUsize = AtomicUsize::new(0);
    static PEAK: AtomicUsize = AtomicUsize::new(0);
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    struct Meter;
    #[global_allocator]
    static ALLOC: Meter = Meter;
    // SAFETY: forward the caller's exact layout and pointer to System.
    // The default realloc counts a replacement before the old block drops.
    unsafe impl GlobalAlloc for Meter {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let ptr = unsafe { System.alloc(layout) };
            if !ptr.is_null() {
                CALLS.fetch_add(1, Relaxed);
                let now = LIVE.fetch_add(layout.size(), Relaxed) + layout.size();
                PEAK.fetch_max(now, Relaxed);
            }
            ptr
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            LIVE.fetch_sub(layout.size(), Relaxed);
            unsafe { System.dealloc(ptr, layout) };
        }
    }
    pub fn reset() -> usize {
        let base = LIVE.load(Relaxed);
        PEAK.store(base, Relaxed);
        CALLS.store(0, Relaxed);
        base
    }
    pub fn read(base: usize) -> (usize, usize) {
        assert_eq!(LIVE.load(Relaxed), base);
        (CALLS.load(Relaxed), PEAK.load(Relaxed) - base)
    }
}

fn workload(use_k: bool, rounds: usize) -> (u128, u64) {
    let mut text = String::with_capacity(64);
    let mut dst = [0u8; 64];
    let mut hash = 0u64;
    #[cfg(memory)]
    let base = heap::reset();
    let start = Instant::now();
    for _ in 0..rounds {
        for value in black_box(INPUTS) {
            let bytes = if use_k {
                let x = num_k::num_parse_f64(value.as_bytes()).unwrap();
                assert_eq!(x.status, 0);
                let w = num_k::num_push_js(&mut dst, 0, x.bits).unwrap();
                assert_eq!(w.status, 0);
                &dst[..w.end as usize]
            } else {
                text.clear();
                exact_num::push_js(exact_num::parse_f64(value).unwrap(), &mut text);
                text.as_bytes()
            };
            hash = hash.rotate_left(7) ^ bytes.len() as u64;
            for b in bytes {
                hash = hash.wrapping_mul(31).wrapping_add(u64::from(*b));
            }
        }
    }
    let elapsed = start.elapsed().as_nanos();
    #[cfg(memory)]
    {
        let (calls, peak) = heap::read(base);
        println!(
            "use_k={use_k} values={} allocations={calls} peak_bytes={peak}",
            rounds * INPUTS.len()
        );
    }
    (elapsed, black_box(hash))
}

fn main() {
    if cfg!(memory) {
        assert_eq!(workload(false, 1).1, workload(true, 1).1);
        return;
    }
    println!("parse_f64_then_push_js,values,rust_ns,k_ns,checksum");
    for sample in 0..4 {
        let first = workload(sample % 2 == 1, 512);
        let second = workload(sample % 2 == 0, 512);
        let (r, k) = if sample % 2 == 0 {
            (first, second)
        } else {
            (second, first)
        };
        assert_eq!(r.1, k.1);
        println!(
            "{sample},{},{},{},{:016x}",
            512 * INPUTS.len(),
            r.0,
            k.0,
            r.1
        );
    }
}

use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    sync::atomic::{AtomicU64, Ordering::Relaxed},
    time::Instant,
};

struct Meter;
static BYTES: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static ALLOC: Meter = Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        BYTES.fetch_add(l.size() as u64, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}

fn measure(k: bool) -> (u128, u64, u64) {
    BYTES.store(0, Relaxed);
    let start = Instant::now();
    let result = work(black_box(k));
    (start.elapsed().as_nanos(), BYTES.load(Relaxed), result)
}

fn main() {
    let a = measure(false);
    let b = measure(true);
    assert_eq!(a.2, b.2);
    println!("pair,rust_ns,k_ns,rust_allocated_bytes,k_allocated_bytes,checksum");
    for i in 0..9 {
        let first = measure(i % 2 == 1);
        let last = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 {
            (first, last)
        } else {
            (last, first)
        };
        assert_eq!(r.2, k.2);
        println!("{i},{},{},{},{},{}", r.0, k.0, r.1, k.1, k.2);
    }
}
fn work(k: bool) -> u64 {
    let mut h = 0u64;
    for i in 0..1_000_000u32 {
        let key = black_box(i % 1024 + 1);
        let value = black_box(i.wrapping_mul(2654435761) % 2048);
        let inline = if k {
            sq_k::sq_cell(key, value, 1002).unwrap()
        } else {
            value == 0 || record_bytes(key as usize, value as usize) <= 1002
        };
        h = h.wrapping_mul(33).wrapping_add(u64::from(inline));
    }
    h
}

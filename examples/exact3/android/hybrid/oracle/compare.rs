use exact_android::fields;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

mod traits {
    include!(concat!(env!("AH_ABI"), "/traits.rs"));
}

struct Counter;
static BYTES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static COUNT: Counter = Counter;

const N: u32 = 1_000_000;

#[inline(never)]
fn rust(x: u32) -> u32 {
    fields::pack_traits(x, x >> 3, x >> 6, x >> 9, x & 1 != 0, x & 2 != 0, x & 4 != 0, x & 8 != 0)
}

#[inline(never)]
fn laser(x: u32) -> u32 {
    traits::ah_fields_pack_traits(x, x >> 3, x >> 6, x >> 9, x & 1 != 0, x & 2 != 0,
                                  x & 4 != 0, x & 8 != 0).unwrap()
}

fn timed(f: fn(u32) -> u32) -> (u128, usize, u64) {
    let mut total = 0u64;
    let before = BYTES.load(Ordering::Relaxed);
    let start = Instant::now();
    for i in 0..N {
        total += u64::from(f(black_box(i.wrapping_mul(2654435761))));
    }
    (start.elapsed().as_nanos(), BYTES.load(Ordering::Relaxed) - before, total)
}

fn bench() {
    for pair in 0..=9 {
        let (r, k) = if pair % 2 == 0 {
            (timed(rust), timed(laser))
        } else {
            let k = timed(laser);
            (timed(rust), k)
        };
        assert_eq!(r.2, k.2);
        if pair != 0 {
            println!("pack\t{N}\t{pair}\t{}\t{}\t{}\t{}\t{}", r.0, k.0, r.1, k.1, k.2);
        }
    }
}

fn main() { bench() }

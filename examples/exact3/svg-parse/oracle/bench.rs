//! Matched parse_d_commands calls including creation and drop of Rust results.
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

mod constants {
    include!(concat!(env!("D"), "/constants.rs"));
}
mod k {
    include!(concat!(env!("D"), "/abi/svg.rs"));
}
#[path = "adapter/path.rs"]
mod path;
#[path = "adapter/transform.rs"]
mod transform;

struct Count;
static BYTES: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOC: Count = Count;
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}

const INPUT: &str = "M0 0 L10 0 L10 10 Z";
fn run(laser: bool) -> (u128, usize, usize) {
    let before = BYTES.load(Relaxed);
    let calls = CALLS.load(Relaxed);
    let start = Instant::now();
    for _ in 0..20000 {
        let s = black_box(INPUT);
        if laser {
            drop(black_box(path::parse_d_commands(s)))
        } else {
            drop(black_box(exact_svg_parse::parse_d_commands(s)))
        }
    }
    (
        start.elapsed().as_nanos(),
        CALLS.load(Relaxed) - calls,
        BYTES.load(Relaxed) - before,
    )
}
fn main() {
    let rust = exact_svg_parse::parse_d_commands(INPUT);
    let k = path::parse_d_commands(INPUT);
    assert_eq!(format!("{rust:?}"), format!("{k:?}"));
    println!("rectangle 20000 calls per arm, elapsed ns, allocation requests and requested bytes");
    for i in 0..3 {
        let (r, k) = if i % 2 == 0 {
            (run(false), run(true))
        } else {
            let k = run(true);
            (run(false), k)
        };
        println!("Rust {r:?} K {k:?}");
    }
}

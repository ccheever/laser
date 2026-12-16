use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

struct Heap;
static CALLS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static HEAP: Heap = Heap;

#[allow(dead_code)]
mod at_bridge {
    include!("abi/selection.rs");
}
mod reference {
    include!("reference.in");
}
mod linked {
    include!("linked.in");
}

type Query = fn(&str) -> Vec<&'static str>;

fn sample(query: Query, cases: &[&str], expected: &[Vec<&'static str>]) -> (u128, u64, u64) {
    let query = black_box(query);
    let before = (CALLS.load(Relaxed), BYTES.load(Relaxed));
    let start = Instant::now();
    for _ in 0..5000 {
        for (input, answer) in cases.iter().zip(expected) {
            let actual = query(black_box(input));
            assert_eq!(&actual, answer);
        }
    }
    (start.elapsed().as_nanos(), CALLS.load(Relaxed) - before.0, BYTES.load(Relaxed) - before.1)
}

fn main() {
    let cases = [
        "",
        "_ImageLoad\n_SceneImageVie\n_exact_images_snapshot_sourc",
        "_ImagePixels\n_ImageLoader\n_ImageLoader",
        "exact_images_snapshot_source\nImageDiskCache\nImageDecodeScheduler\nImagePixels\nImageLoader\nSceneImageView\nexact_images_clock_shown_create",
    ];
    let rust = reference::image_roots;
    let k = linked::image_roots;
    let expected: Vec<_> = cases.iter().map(|s| rust(s)).collect();
    println!("pair,rust_ns,k_ns,control_ns,rust_allocs,rust_bytes,k_host_allocs,k_host_bytes");
    for i in 0..24 {
        let run = |f| sample(f, &cases, &expected);
        let (r, l) = if i % 2 == 0 {
            (run(rust as Query), run(k as Query))
        } else {
            let first = run(k as Query);
            (run(rust as Query), first)
        };
        let control = run(rust as Query);
        if i >= 3 {
            println!("{},{},{},{},{},{},{},{}", i - 3, r.0, l.0, control.0, r.1, r.2, l.1, l.2);
        }
    }
}

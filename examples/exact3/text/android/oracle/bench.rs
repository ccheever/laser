use exact_layout::Glyph;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::Instant,
};
struct Counting;
static BYTES: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static HEAP: Counting = Counting;
fn sample(src: &[Glyph], f: fn(&mut [Glyph], bool)) -> (u128, usize, usize, u64) {
    let mut dst = src.to_vec();
    BYTES.store(0, Relaxed);
    CALLS.store(0, Relaxed);
    let mut hash = 0u64;
    let start = Instant::now();
    for i in 0..10000 {
        dst.copy_from_slice(black_box(src));
        f(black_box(&mut dst), i % 2 == 1);
        for g in black_box(&dst) {
            hash = hash.wrapping_mul(33).wrapping_add(g.cluster.into());
        }
    }
    (
        start.elapsed().as_nanos(),
        CALLS.load(Relaxed),
        BYTES.load(Relaxed),
        hash,
    )
}
fn main() {
    let src: Vec<_> = (0..256)
        .map(|i| Glyph {
            id: i,
            advance: 1.,
            x_offset: 0.,
            y_offset: 0.,
            cluster: (i * 37) % 251,
        })
        .collect();
    println!("monotone-256 x10000, elapsed ns and allocation counts/bytes per batch");
    println!(
        "pair rust_ns k_adapter_ns rust_again_ns rust_allocs rust_bytes k_allocs k_bytes checksum"
    );
    for i in 0..9 {
        let r = || sample(&src, exact_text_android::monotone_clusters);
        let k = || sample(&src, ta_adapter::monotone_clusters);
        let (a, b) = if i % 2 == 0 {
            (r(), k())
        } else {
            let b = k();
            (r(), b)
        };
        let c = r();
        assert_eq!(a.3, b.3);
        assert_eq!(a.3, c.3);
        println!(
            "{i} {} {} {} {} {} {} {} {}",
            a.0, b.0, c.0, a.1, a.2, b.1, b.2, b.3
        )
    }
}

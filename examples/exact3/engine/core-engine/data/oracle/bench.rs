mod k {
    include!("abi/data.rs");
}
use std::{hint::black_box, time::Instant};
// Only this single-threaded benchmark binary installs the counting allocator.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
static REQUESTED: AtomicUsize = AtomicUsize::new(0);
struct Count;
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        REQUESTED.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static HEAP: Count = Count;
const COUNT: u64 = 100_000;
fn run(laser: bool) -> (u128, usize) {
    let mut rows = [0; 67];
    let mut spare = [0; 67];
    let mut rust = engine::<true>();
    REQUESTED.store(0, Ordering::Relaxed);
    let start = Instant::now();
    for i in 0..COUNT {
        let n = black_box(i % 8);
        let seq = black_box(i / 8 + 1);
        if laser {
            assert_eq!(
                k::ce_publish_module_value(
                    &mut rows,
                    &mut [0; 2],
                    &mut spare,
                    1,
                    true,
                    0,
                    true,
                    true,
                    n,
                    n,
                    seq,
                    0
                )
                .unwrap(),
                33
            );
            assert_eq!(
                k::ce_publish_module_value(
                    &mut rows,
                    &mut [0; 2],
                    &mut spare,
                    1,
                    true,
                    0,
                    true,
                    true,
                    n,
                    n,
                    seq,
                    1
                )
                .unwrap(),
                34
            );
        } else {
            rust.session = Some(Session(Some(n as usize)));
            let cap = Capability { record: Work(n) };
            assert_eq!(
                rust.publish_module_value(&cap, seq, Value(true)),
                Verdict::Accepted
            );
        }
    }
    let elapsed = start.elapsed().as_nanos();
    let allocated = REQUESTED.load(Ordering::Relaxed);
    let sum: u64 = if laser {
        rows[3..].chunks(2).map(|p| p[1]).sum()
    } else {
        rust.module_samples.values().map(|p| p.1).sum()
    };
    assert_eq!(sum, COUNT);
    (elapsed, allocated)
}
fn main() {
    println!("eight resources, {COUNT} commits, Rust ns, K ns, Rust heap bytes, K heap bytes");
    for i in 0..9 {
        let a = run(i % 2 == 1);
        let b = run(i % 2 == 0);
        if i % 2 == 0 {
            println!("{} {} {} {}", a.0, b.0, a.1, b.1)
        } else {
            println!("{} {} {} {}", b.0, a.0, b.1, a.1)
        }
    }
    println!(
        "K table bytes {} Rust inline tree bytes {} plus nodes",
        std::mem::size_of::<[u64; 67]>(),
        std::mem::size_of::<BTreeMap<usize, (u64, u64)>>()
    );
}

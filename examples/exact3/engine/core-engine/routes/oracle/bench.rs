mod k {
    include!("abi/routes.rs");
}
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct Count;
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        BYTES.fetch_add(l.size(), Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
}
#[global_allocator]
static COUNT: Count = Count;
fn main() {
    let mut entries = input(&mut 1209, 32);
    for ordered in [false, true] {
        if ordered {
            entries.sort_by_key(|e| e.0.order);
        }
        let rust = || covered(black_box(entries.iter()), Some(&(1..27)));
        let laser = || {
            let data = flatten(black_box(&entries));
            let n = entries.len();
            let mut output = vec![0; n];
            let got = k::ce_routes_covered(
                &data,
                true,
                1,
                27,
                &mut vec![0; n],
                &mut vec![0; n],
                &mut output,
            )
            .unwrap();
            output.truncate(got as usize);
            output
        };
        assert_eq!(rust(), laser());
        for i in 0..6 {
            for use_k in [i % 2 == 0, i % 2 == 1] {
                let t = Instant::now();
                BYTES.store(0, Relaxed);
                let mut count = 0;
                for _ in 0..5000 {
                    count += black_box(if use_k { laser() } else { rust() }).len();
                }
                let bytes = BYTES.load(Relaxed);
                let ns = t.elapsed().as_nanos();
                println!("ordered={ordered} pair={i} K={use_k} ns={ns} allocated_bytes={bytes} nodes={count}");
            }
        }
    }
}

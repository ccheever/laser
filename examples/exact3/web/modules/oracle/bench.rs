use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};
static BYTES: AtomicUsize = AtomicUsize::new(0);
struct Count;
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
static ALLOC: Count = Count;
mod adapter {
    include!(env!("ADAPTER"));
}
fn main() {
    let s = format!(
        "{}addEventListener('pagehide',event=>{{if(event.persisted)return;hidden=true;{}",
        "x".repeat(512),
        "y".repeat(512)
    );
    let p = Plan {
        facts: Facts {
            worlds: Worlds(true),
        },
    };
    let rust = |s| wire(&p, s);
    let k = |s| adapter::attach(true, s);
    assert_eq!(rust(s.clone()), k(s.clone()));
    let measure = |f: &dyn Fn(String) -> Result<String, String>| {
        let now = std::time::Instant::now();
        BYTES.store(0, Relaxed);
        for _ in 0..2000 {
            std::hint::black_box(f(std::hint::black_box(s.clone())).unwrap());
        }
        (now.elapsed().as_nanos(), BYTES.load(Relaxed))
    };
    println!("pair,rust_ns,rust_bytes,k_ns,k_bytes,rust_control_ns,rust_control_bytes");
    for i in 0..7 {
        let (a, b) = if i % 2 == 0 {
            (measure(&rust), measure(&k))
        } else {
            let b = measure(&k);
            (measure(&rust), b)
        };
        let control = measure(&rust);
        println!(
            "{i},{},{},{},{},{},{}",
            a.0, a.1, b.0, b.1, control.0, control.1
        );
    }
}

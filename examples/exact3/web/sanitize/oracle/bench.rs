use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

mod adapter {
    mod k {
        include!(env!("BINDINGS"));
    }
    include!("adapter/script.rs");
}
mod reference {
    include!(env!("SCRIPT_RS"));
}

struct Meter;
static BYTES: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Relaxed);
        CALLS.fetch_add(1, Relaxed);
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
    }

    unsafe fn realloc(&self, p: *mut u8, old: Layout, size: usize) -> *mut u8 {
        BYTES.fetch_add(size, Relaxed);
        CALLS.fetch_add(1, Relaxed);
        System.realloc(p, old, size)
    }
}

#[global_allocator]
static HEAP: Meter = Meter;

fn sample(f: fn(&str) -> String, s: &str) -> (u128, usize, usize) {
    BYTES.store(0, Relaxed);
    CALLS.store(0, Relaxed);
    let start = Instant::now();
    for _ in 0..2000 {
        black_box(f(black_box(s)));
    }
    (
        start.elapsed().as_nanos(),
        BYTES.load(Relaxed),
        CALLS.load(Relaxed),
    )
}

fn main() {
    let s = "hello 😀 --> </script> a > b \u{2028}\u{2029}\n".repeat(32);
    let rust = reference::escape_inline_script;
    let k = adapter::escape_inline_script;
    assert_eq!(rust(&s), k(&s));
    println!(
        "script input={} output={} iterations=2000",
        s.len(),
        rust(&s).len()
    );
    println!("first rust_ns rust_requested_bytes rust_allocs k_ns k_requested_bytes k_allocs");
    for i in 0..10 {
        let (first, second) = if i % 2 == 0 {
            (rust as fn(&str) -> String, k as fn(&str) -> String)
        } else {
            (k as fn(&str) -> String, rust as fn(&str) -> String)
        };
        let a = sample(first, &s);
        let b = sample(second, &s);
        if i >= 2 {
            let (order, r, k) = if i % 2 == 0 {
                ("rust", a, b)
            } else {
                ("k", b, a)
            };
            println!("{order} {} {} {} {} {} {}", r.0, r.1, r.2, k.0, k.1, k.2);
        }
    }
}

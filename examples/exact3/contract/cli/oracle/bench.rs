use contract::{CompileError, MAX_DIAGNOSTICS};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

#[path = "abi/excerpt.rs"]
mod kernel;
#[allow(dead_code)]
mod original;

struct Meter;
static CALLS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static ALLOC: Meter = Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

fn render(k: bool, input: &str) -> String {
    if !k {
        return original::quoted(input, 123, 301, 305);
    }
    let mut dst = [0; 1024];
    let len = kernel::cli_quoted(input.as_bytes(), 123, 301, 305, &mut dst).unwrap();
    String::from_utf8(dst[..usize::try_from(len).unwrap()].to_vec()).unwrap()
}

fn sample(k: bool, text: &str, expected: &str) -> (u128, u64, u64) {
    CALLS.store(0, Relaxed);
    BYTES.store(0, Relaxed);
    let start = Instant::now();
    for _ in 0..2000 {
        assert_eq!(render(k, black_box(text)), expected);
    }
    (
        start.elapsed().as_nanos(),
        CALLS.load(Relaxed),
        BYTES.load(Relaxed),
    )
}

fn main() {
    let text = format!("{}nope{}", "a, ".repeat(100), ", b".repeat(100));
    let expected = render(false, &text);
    assert_eq!(render(true, &text), expected);
    sample(true, &text, &expected);
    sample(false, &text, &expected);
    println!("excerpt604_pair,rust_ns,k_ns,rust_calls,k_calls,rust_bytes,k_bytes");
    for i in 0..9 {
        let first = sample(i % 2 == 1, &text, &expected);
        let second = sample(i % 2 == 0, &text, &expected);
        let (r, k) = if i % 2 == 0 {
            (first, second)
        } else {
            (second, first)
        };
        println!("{i},{},{},{},{},{},{}", r.0, k.0, r.1, k.1, r.2, k.2);
    }
}

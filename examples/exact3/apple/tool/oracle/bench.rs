#[allow(dead_code)]
#[path = "../src/build/gesture_hooks.rs"]
mod gesture_hooks;
mod k {
    include!(concat!(env!("AT_WORK"), "/abi/apple_tool.rs"));
}
use exact_plan::EventKind;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

struct Count;
static CALLS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for Count {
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
static HEAP: Count = Count;

#[inline(never)]
fn rust(event: EventKind) -> bool {
    gesture_hooks::is_gesture_commit(event)
}

#[inline(never)]
fn laser(event: EventKind) -> bool {
    k::at_is_gesture_commit(event as u8).unwrap()
}

fn sample(f: fn(EventKind) -> bool) -> (u128, u64, u64) {
    let f = black_box(f);
    let before = (CALLS.load(Relaxed), BYTES.load(Relaxed));
    let mut sum = 0u32;
    let start = Instant::now();
    for _ in 0..10_000 {
        for &e in black_box(&EventKind::ALL) {
            sum += u32::from(f(black_box(e)));
        }
    }
    let ns = start.elapsed().as_nanos();
    assert_eq!(black_box(sum), 120_000);
    (ns, CALLS.load(Relaxed) - before.0, BYTES.load(Relaxed) - before.1)
}

fn main() {
    println!("pair,rust_ns,k_ns,control_ns,rust_allocs,rust_bytes,k_host_allocs,k_host_bytes");
    for i in 0..24 {
        let (r, k) = if i % 2 == 0 {
            (sample(rust), sample(laser))
        } else {
            let k = sample(laser);
            (sample(rust), k)
        };
        let control = sample(rust);
        if i >= 3 {
            println!("{},{},{},{},{},{},{},{}", i - 3, r.0, k.0, control.0, r.1, r.2, k.1, k.2);
        }
    }
}

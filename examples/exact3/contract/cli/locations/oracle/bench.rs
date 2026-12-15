use sha2::{Digest, Sha256};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

#[allow(dead_code, unused_imports)]
mod kernel {
    include!(concat!(env!("LOC_WORK"), "/abi/loc.rs"));
}

struct Meter;
static BYTES: AtomicU64 = AtomicU64::new(0);
static CALLS: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static ALLOC: Meter = Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        CALLS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

fn digest(mode: usize, data: &[u8]) -> String {
    if mode == 2 {
        return contract::plan_digest(data);
    }
    let mut result = vec![0; 64];
    if mode == 1 {
        assert_eq!(kernel::cli_plan_digest(data, &mut result).unwrap(), 64);
    } else {
        let hex = b"0123456789abcdef";
        for (i, byte) in Sha256::digest(data).into_iter().enumerate() {
            result[2 * i] = hex[(byte >> 4) as usize];
            result[2 * i + 1] = hex[(byte & 15) as usize];
        }
    }
    String::from_utf8(result).unwrap()
}

fn main() {
    let plan = contract::compile_path(std::path::Path::new("apps/hello/app.contract"))
        .unwrap()
        .encode();
    let answer = contract::plan_digest(&plan);
    for m in 0..3 {
        assert_eq!(digest(m, &plan), answer);
    }
    println!("pair,order,mode,bytes,iterations,ns,allocs,allocated_bytes");
    for i in 0..9 {
        let mut order = [0, 1, 2, 3];
        order.rotate_left(i % 4);
        for (j, mode) in order.into_iter().enumerate() {
            CALLS.store(0, Relaxed);
            BYTES.store(0, Relaxed);
            let start = Instant::now();
            for _ in 0..256 {
                assert_eq!(digest(mode % 3, black_box(&plan)), answer);
            }
            let elapsed = start.elapsed().as_nanos();
            let calls = CALLS.load(Relaxed);
            let bytes = BYTES.load(Relaxed);
            println!(
                "{i},{j},{},{},256,{elapsed},{calls},{bytes}",
                ["rust", "k", "shipping", "control"][mode],
                plan.len()
            );
        }
    }
}

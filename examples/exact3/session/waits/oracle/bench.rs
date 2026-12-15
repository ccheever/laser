use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::{hint::black_box, time::Instant};
#[allow(dead_code)]
mod k {
    include!(concat!(env!("OUT_DIR"), "/waits.rs"));
}
include!(concat!(env!("OUT_DIR"), "/reference.rs"));

struct Meter;
static BYTES: AtomicU64 = AtomicU64::new(0);
static CALLS: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static ALLOC: Meter = Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        BYTES.fetch_add(l.size() as u64, Relaxed);
        CALLS.fetch_add(1, Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
}
fn run(k: bool, i: u64) -> Result<String, String> {
    let (a, b, c, w, h) = (
        i.wrapping_mul(6364136223846793005),
        i + 1,
        i,
        i ^ 1,
        i & 2 != 0,
    );
    if !k {
        return presented(a, b, c, w, h);
    }
    let mut dst = vec![0; 128];
    loop {
        let r = k::ses_wait_revisions(a, b, c, w, h, &mut dst).unwrap();
        let size = r as u32 as usize;
        if r >> 32 == 1 {
            dst.resize(size, 0);
            continue;
        }
        dst.truncate(size);
        let s = String::from_utf8(dst).unwrap();
        return match r >> 32 {
            0 => Ok(s),
            5 => Err(s),
            _ => panic!(),
        };
    }
}
const COUNT: u64 = 20000;
fn sample(k: bool) -> (u128, u64, u64, u64) {
    CALLS.store(0, Relaxed);
    BYTES.store(0, Relaxed);
    let mut check = 0;
    let start = Instant::now();
    for i in 0..COUNT {
        let r = black_box(run(k, black_box(i)));
        check += r.is_ok() as u64 + r.unwrap_or_else(|e| e).len() as u64;
    }
    (
        start.elapsed().as_nanos(),
        CALLS.load(Relaxed),
        BYTES.load(Relaxed),
        check,
    )
}
fn main() {
    for i in 0..COUNT {
        assert_eq!(run(false, i), run(true, i));
    }
    println!("pair,calls,rust_ns,k_ns,rust_allocs,k_allocs,rust_bytes,k_bytes,checksum");
    for i in 0..9 {
        let (a, b) = if i % 2 == 0 {
            (sample(false), sample(true))
        } else {
            let b = sample(true);
            (sample(false), b)
        };
        assert_eq!(a.3, b.3);
        println!(
            "{i},{COUNT},{},{},{},{},{},{},{}",
            a.0, b.0, a.1, b.1, a.2, b.2, b.3
        );
    }
}

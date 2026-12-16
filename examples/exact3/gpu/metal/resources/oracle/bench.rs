use std::alloc::{GlobalAlloc, Layout, System};
use std::hash::Hasher;
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;
#[allow(unused_imports, dead_code)]
mod k {
    include!("abi/gm_resources.rs");
}

struct Meter;
static BYTES: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOCATOR: Meter = Meter;

unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        BYTES.fetch_add(l.size(), Relaxed);
        CALLS.fetch_add(1, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, l: Layout) {
        unsafe { System.dealloc(ptr, l) }
    }
}

fn sample(k: bool, data: &[u8], seed: u64) -> (u128, usize, usize, u64) {
    let mut word = seed;
    let bytes = BYTES.load(Relaxed);
    let calls = CALLS.load(Relaxed);
    let start = Instant::now();
    for _ in 0..100000 {
        let data = black_box(data);
        word = if k {
            k::gm_resources_bytes(word, data).unwrap()
        } else {
            let mut orig = FxHasher(word);
            orig.write(data);
            orig.finish()
        };
    }
    (start.elapsed().as_nanos(), CALLS.load(Relaxed)-calls, BYTES.load(Relaxed)-bytes, word)
}

fn main() {
    println!("resource_hash128_100k,k_first,rust_ns,k_ns,rust_allocs,k_allocs,rust_bytes,k_bytes,word");
    let data: [u8;128] = std::array::from_fn(|i| i as u8);
    for i in 0..11 {
        let first = i % 2 == 1;
        let a = sample(first,&data,i);
        let b = sample(!first,&data,i);
        let (r,k) = if first { (b,a) } else { (a,b) };
        assert_eq!(r.3,k.3);
        println!("{i},{first},{},{},{},{},{},{},{}",r.0,k.0,r.1,k.1,r.2,k.2,k.3);
    }
}

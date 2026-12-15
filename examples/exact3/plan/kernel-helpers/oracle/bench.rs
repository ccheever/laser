use exact_plan_kernel_helpers::uses::Uses;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    sync::atomic::{AtomicU64, Ordering::Relaxed},
    time::Instant,
};
mod k {
    include!(env!("KH_ABI"));
}
#[link(name = "kh", kind = "static")]
unsafe extern "C" {}
struct Count;
static BYTES: AtomicU64 = AtomicU64::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        BYTES.fetch_add(l.size() as u64, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static COUNT: Count = Count;
fn sample(laser: bool) -> (u128, u64, u64) {
    let input = "auth.session example\nsqlite.open notes\nsecret.keep token user-presence optional\ndevice.local-auth lock";
    let mut total = 0;
    let before = BYTES.load(Relaxed);
    let at = Instant::now();
    for _ in 0..10000 {
        let text = black_box(input);
        let bits = if laser {
            k::kh_with_grants(0, text.as_bytes()).unwrap()
        } else {
            Uses::NONE
                .with_grants(text)
                .iter()
                .fold(0, |bits, c| bits | (1 << c as u32))
        };
        total += black_box(bits);
    }
    (at.elapsed().as_nanos(), BYTES.load(Relaxed) - before, total)
}
fn main() {
    println!("mixed_grants_10000,rust_ns,k_ns,rust_heap_bytes,k_rust_heap_bytes,checksum");
    for i in 0..10 {
        let mut a = sample(i % 2 == 1);
        let mut b = sample(i % 2 == 0);
        if i % 2 == 1 {
            std::mem::swap(&mut a, &mut b)
        }
        assert_eq!(a.2, b.2);
        if i > 0 {
            println!("{i},{},{},{},{},{}", a.0, b.0, a.1, b.1, a.2)
        }
    }
}

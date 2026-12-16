use std::hint::black_box;
use std::time::Instant;
use std::alloc::{GlobalAlloc,Layout,System};
use std::sync::atomic::{AtomicU64,Ordering::Relaxed};
struct Count;
static BYTES: AtomicU64=AtomicU64::new(0);
static CALLS: AtomicU64=AtomicU64::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout:Layout)->*mut u8{
        BYTES.fetch_add(layout.size() as u64,Relaxed);
        CALLS.fetch_add(1,Relaxed);
        unsafe{System.alloc(layout)}
    }
    unsafe fn dealloc(&self,p:*mut u8,layout:Layout){unsafe{System.dealloc(p,layout)}}
}
#[global_allocator]
static ALLOC:Count=Count;
mod k { include!("abi/access.rs"); }
include!("reference.rs");
include!("inputs.rs");

fn laser(fixture: &str, pid: u32) -> String {
    let mut dst = vec![0; fixture.len() + 30];
    let n = k::at_access_socket(fixture.as_bytes(), pid, &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}
fn run(f: fn(&str, u32) -> String) -> (u128, u64, u64) {
    let bytes = BYTES.load(Relaxed);
    let calls = CALLS.load(Relaxed);
    let t = Instant::now();
    for _ in 0..2000 {
        for &(fixture, pid) in INPUTS {
            black_box(f(black_box(fixture), black_box(pid)));
        }
    }
    (t.elapsed().as_nanos(), BYTES.load(Relaxed)-bytes, CALLS.load(Relaxed)-calls)
}
fn main() {
    for &(name, pid) in INPUTS {
        assert_eq!(reference(name,pid), laser(name,pid));
    }
    for i in 0..9 {
        let (a,b) = if i%2 == 0 {
            (run(reference), run(laser))
        } else {
            let b = run(laser);
            (run(reference), b)
        };
        let c = run(reference);
        println!("{} {} {} {} {} {} {}", a.0, b.0, a.1, b.1, a.2, b.2, c.0);
    }
}

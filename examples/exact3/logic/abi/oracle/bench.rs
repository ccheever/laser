use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

mod k {
    include!(env!("LABI_BINDINGS"));
}
#[link(name = "logic", kind = "static")]
extern "C" {}

struct Count;
static BYTES: AtomicUsize = AtomicUsize::new(0);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static HEAP: Count = Count;

fn measure(data: &[u8], expected: &[u8], laser: bool) -> (u128, usize, usize) {
    ALLOCS.store(0, Relaxed);
    BYTES.store(0, Relaxed);
    let start = Instant::now();
    for _ in 0..10000 {
        let input = black_box(data);
        let got = if laser {
            let n = k::labi_simple(1, input, &mut []).unwrap();
            let mut buf = vec![0; n as usize];
            assert_eq!(k::labi_simple(1, input, &mut buf).unwrap(), n);
            buf
        } else {
            exact_logic_abi::bind_request(input).unwrap()
        };
        assert_eq!(black_box(got.as_slice()), expected);
    }
    (
        start.elapsed().as_nanos(),
        ALLOCS.load(Relaxed),
        BYTES.load(Relaxed),
    )
}
fn main() {
    let data = [42; 4096];
    let expected = exact_logic_abi::bind_request(&data).unwrap();
    println!("pair,k_first,rust_ns,k_ns,rust_calls,k_calls,rust_bytes,k_bytes");
    for i in 0..10 {
        let first = i % 2 == 1;
        let a = measure(&data, &expected, first);
        let b = measure(&data, &expected, !first);
        let (r, k) = if first { (b, a) } else { (a, b) };
        if i != 0 {
            println!(
                "{i},{first},{},{},{},{},{},{}",
                r.0, k.0, r.1, k.1, r.2, k.2
            );
        }
    }
}

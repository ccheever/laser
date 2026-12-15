use contract::BakeError;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

struct Count;
static BYTES: AtomicU64 = AtomicU64::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static ALLOC: Count = Count;

fn main() {
    let p = contract::compile(&src("")).unwrap();
    let bytes = plan::pack(&p);
    let mut dst = [0u8; 256];
    println!("pair,implementation,iterations,ns,rust_heap_bytes,input_loan,output_loan");
    for pair in 0..9 {
        for j in 0..2 {
            let k = (pair + j) % 2 == 1;
            let name = if k { "K" } else { "Rust" };
            BYTES.store(0, Relaxed);
            let start = Instant::now();
            for _ in 0..100_000 {
                if k {
                    assert_eq!(
                        cli_k::cli_midi_shape(black_box(&bytes), black_box(&mut dst)).unwrap(),
                        0
                    );
                } else {
                    assert!(midi::shape(black_box(&p)).is_ok());
                }
            }
            let ns = start.elapsed().as_nanos();
            let heap = BYTES.load(Relaxed);
            let loans = if k { (bytes.len(), dst.len()) } else { (0, 0) };
            println!("{pair},{name},100000,{ns},{heap},{},{}", loans.0, loans.1);
        }
    }
}

include!("abi/components.rs");
include!("original.rs");
use std::{hint::black_box, time::Instant, alloc::{GlobalAlloc, Layout, System},
          sync::atomic::{AtomicUsize, Ordering::Relaxed}};
struct Count;
static CALLS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size(), Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p,l)
    }
}
#[global_allocator]
static A:Count=Count;
fn run(k:bool) -> (u128,usize,usize,usize) {
    CALLS.store(0,Relaxed);
    BYTES.store(0,Relaxed);
    let start=Instant::now();
    let mut checksum=0;
    for i in 0..100_000u32 {
        let base=black_box(["Badge","Écran","Row","Choice$pop"][(i/4%4) as usize]);
        let flags=black_box(i%4);
        let name=if k {
            let mut dst=vec![0;base.len()+9];
            let n=ffi::cl_components_def_name(base.as_bytes(),flags,&mut dst).unwrap();
            assert!(n as usize<=dst.len());
            dst.truncate(n as usize);
            String::from_utf8(dst).unwrap()
        } else {
            ContextKey{popover_child:flags&2!=0,a11y_merged:flags&1!=0}.def_name(base)
        };
        checksum+=black_box(name).len();
    }
    (start.elapsed().as_nanos(),CALLS.load(Relaxed),BYTES.load(Relaxed),checksum)
}
fn main(){
    println!("definition_names 100000 calls per arm, ns allocations requested_bytes checksum");
    for i in 0..8 {
        let a=run(i%2==0);
        let b=run(i%2!=0);
        assert_eq!(a.3,b.3);
        let (r,k)=if i%2==0 {(b,a)} else {(a,b)};
        println!("{i} rust {r:?} k {k:?}");
    }
}

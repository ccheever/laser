use std::alloc::{GlobalAlloc,Layout,System};
use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
use std::{hint::black_box,time::Instant};
mod k {include!(env!("BINDINGS"));}
struct Meter;
static TOTAL:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Meter {
 unsafe fn alloc(&self,l:Layout)->*mut u8{TOTAL.fetch_add(l.size(),Relaxed);unsafe{System.alloc(l)}}
 unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}
}
#[global_allocator]static M:Meter=Meter;
fn timed(f:fn(u32)->u32)->(u128,usize,u32){
 let before=TOTAL.load(Relaxed);
 let t=Instant::now();
 let mut checksum=0u32;
 for i in 0..COUNT {checksum=checksum.wrapping_add(black_box(f(black_box(i))));}
 (t.elapsed().as_nanos(),TOTAL.load(Relaxed)-before,checksum)
}
fn main(){
 println!("round,calls,rust_ns,k_ns,rust_allocated_bytes,k_allocated_bytes,checksum");
 for i in 0..7{
 let (a,b)=if i%2==0 {(timed(reference),timed(port))} else {let b=timed(port);(timed(reference),b)};
 assert_eq!(a.2,b.2);
 println!("{i},{COUNT},{},{},{},{},{}",a.0,b.0,a.1,b.1,a.2);
 }
}

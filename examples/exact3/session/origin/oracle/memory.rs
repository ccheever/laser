// Count requested bytes while reading one million matching close
// observations. Timing uses a separate executable without instrumentation.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64,Ordering::Relaxed};
static BYTES: AtomicU64=AtomicU64::new(0);
static CALLS: AtomicU64=AtomicU64::new(0);
struct Count;
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self,l:Layout)->*mut u8{
        CALLS.fetch_add(1,Relaxed);
        BYTES.fetch_add(l.size() as u64,Relaxed);
        unsafe{System.alloc(l)}
    }
    unsafe fn dealloc(&self,p:*mut u8,l:Layout) {unsafe{System.dealloc(p,l)}}
}
#[global_allocator]
static COUNT: Count=Count;
fn main(){
    for arm in [false,true]{
        let count=CALLS.load(Relaxed);
        let bytes=BYTES.load(Relaxed);
        let (_,accepted)=sample(arm);
        let n=CALLS.load(Relaxed)-count;
        let size=BYTES.load(Relaxed)-bytes;
        println!("{arm},{n},{size},{accepted}");
    }
}

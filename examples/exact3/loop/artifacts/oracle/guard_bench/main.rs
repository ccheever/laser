use std::ffi::OsString;
use std::path::{Path,PathBuf};
use std::os::unix::ffi::OsStringExt;
use std::process::Command;
use std::hint::black_box;
use std::time::Instant;
mod art_abi;
mod process {
// GROUPS
}
mod evidence {
// GROW
}
// FRAMING
// TYPE
impl Guard {
// STOCK
// ADAPTER
}
// FIXTURE

#[cfg(allocations)]
mod cost {
    use std::alloc::{GlobalAlloc,Layout,System};
    use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
    static CALLS:AtomicUsize=AtomicUsize::new(0);
    static BYTES:AtomicUsize=AtomicUsize::new(0);
    struct Count;
    fn charge(n:usize) {
        CALLS.fetch_add(1,Relaxed);
        BYTES.fetch_add(n,Relaxed);
    }
    unsafe impl GlobalAlloc for Count {
        unsafe fn alloc(&self,l:Layout)->*mut u8 {charge(l.size());unsafe {System.alloc(l)}}
        unsafe fn alloc_zeroed(&self,l:Layout)->*mut u8 {charge(l.size());unsafe {System.alloc_zeroed(l)}}
        unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe {System.dealloc(p,l)}}
        unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8 {charge(n);unsafe {System.realloc(p,l,n)}}
    }
    #[global_allocator]
    static HEAP:Count=Count;
    pub fn snapshot()->(usize,usize){(CALLS.load(Relaxed),BYTES.load(Relaxed))}
}

type Variant=fn(&Guard,&mut Command);
fn build(g:&Guard,f:Variant)->Command{
    let mut c=Command::new("cargo");
    f(g,&mut c);
    c
}
fn batch(rows:&[Guard],f:Variant,repeat:usize)->u128{
    let start=Instant::now();
    for _ in 0..repeat {
        for row in rows {black_box(build(black_box(row),f));}
    }
    start.elapsed().as_nanos()
}
fn main(){
    let rows:Vec<_>=(0..128u32).map(|i|fixture(i.wrapping_mul(2654435761),false)).collect();
    for row in &rows{
        let a=build(row,Guard::stock);
        let b=build(row,Guard::environment);
        assert!(a.get_envs().eq(b.get_envs()));
    }
    #[cfg(allocations)]
    for f in [Guard::stock as Variant,Guard::environment]{
        let (a,b)=cost::snapshot();
        batch(&rows,f,1);
        let (c,d)=cost::snapshot();
        println!("{},{}",c-a,d-b);
    }
    #[cfg(not(allocations))]
    let batches=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    #[cfg(not(allocations))]
    for i in 0..12{
        let (a,b)=(Guard::stock as Variant,Guard::environment as Variant);
        let (x,y)=if i%2==0 {(a,b)}else{(b,a)};
        let t=batch(&rows,x,batches);
        let u=batch(&rows,y,batches);
        let v=batch(&rows,x,batches);
        println!("{t},{u},{v}");
    }
}

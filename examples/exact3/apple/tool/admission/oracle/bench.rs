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
mod k {include!("abi/admission.rs");}
include!("reference.rs");
include!("inputs.rs");
fn laser(s:&str)->(Option<String>,Option<String>){
    let mut dst=[0;256];
    let n=k::at_format_refusal_guidance(s.as_bytes(),&mut dst).unwrap();
    assert!(n>=0);
    if n==0{return (None,None)}
    let mut parts=dst[..n as usize].split(|&x|x==0).map(|x|String::from_utf8(x.into()).unwrap());
    (parts.next(),parts.next())
}
fn run(k:bool)->(u128,u64,u64){
    let before=BYTES.load(Relaxed);
    let calls=CALLS.load(Relaxed);
    let t=Instant::now();
    for _ in 0..2000 {
        for &s in INPUTS{
            black_box(if k{laser(black_box(s))}else{format_refusal_guidance(black_box(s))});
        }
    }
    (t.elapsed().as_nanos(),BYTES.load(Relaxed)-before,CALLS.load(Relaxed)-calls)
}
fn main(){
    let mut seed=4217u32;
    let mut buf=[0;160];
    let mut compared=0;
    for _ in 0..1_000_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n=(seed%63) as usize;
        for (j,x) in buf[..n].iter_mut().enumerate(){*x=(seed.rotate_left(j as u32)%128) as u8}
        let word=INPUTS[seed as usize%INPUTS.len()].as_bytes();
        let size=if seed&32==0{word.len()}else{word.len().saturating_sub(1)};
        buf[n..n+size].copy_from_slice(&word[..size]);
        if let Ok(s)=std::str::from_utf8(&buf[..n+size]){
            compared+=1;
            assert_eq!(format_refusal_guidance(s),laser(s),"{s:?}");
        }
    }
    assert_eq!(compared,1_000_000);
    println!("{compared}");
    for i in 0..9 {
        let (a,b)=if i%2==0{(run(false),run(true))}else{let b=run(true);(run(false),b)};
        println!("{} {} {} {} {} {}",a.0,b.0,a.1,b.1,a.2,b.2)
    }
}

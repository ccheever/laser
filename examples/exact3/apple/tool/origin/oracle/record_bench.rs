// Same owned output and caller inputs for all three arms. Count requests
// in an untimed build to avoid charging allocation telemetry to either arm.
use std::{hint::black_box,time::Instant};
include!("benchmark_types.rs");
include!("benchmark_stock.rs");
mod adapter {
    use crate::{contract,k};
    include!("benchmark_adapter.rs");
}

#[cfg(count)]
mod memory {
    use std::alloc::{GlobalAlloc,Layout,System};
    use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
    pub static CALLS:AtomicUsize=AtomicUsize::new(0);
    pub static BYTES:AtomicUsize=AtomicUsize::new(0);
    pub struct Counting;
    #[global_allocator]
    static ALLOCATOR:Counting=Counting;
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self,l:Layout)->*mut u8 {
            CALLS.fetch_add(1,Relaxed);
            BYTES.fetch_add(l.size(),Relaxed);
            System.alloc(l)
        }
        unsafe fn dealloc(&self,p:*mut u8,l:Layout){System.dealloc(p,l)}
        unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{
            CALLS.fetch_add(1,Relaxed);
            BYTES.fetch_add(n,Relaxed);
            System.realloc(p,l,n)
        }
    }
    pub fn read()->(usize,usize){(CALLS.load(Relaxed),BYTES.load(Relaxed))}
}

type Read=fn(&contract::AuthManifest,&[String])->Result<String,String>;
#[inline(never)]
fn sample(read:Read,a:&contract::AuthManifest,kept:&[String],n:usize)->(u128,usize){
    let t=Instant::now();
    let mut sum=0;
    for _ in 0..n {
        let s=read(black_box(a),black_box(kept)).unwrap();
        sum+=black_box(s).len();
    }
    (t.elapsed().as_nanos(),sum)
}
fn main(){
    let a=contract::AuthManifest{
        issuer:"https://example.test".into(),authorization_endpoint:"/start".into(),
        token_endpoint:"/finish".into(),client_id:"δ".into(),callback:"example:/record".into(),
        secret:"primary".into(),scopes:vec!["a".into(),"b".into()],
    };
    let kept:Vec<String>=["extra","primary","extra","二","extra"].map(String::from).into();
    let reference=record(&a,&kept).unwrap();
    assert_eq!(reference,adapter::record(&a,&kept).unwrap());
    let n=20_000;
    let funcs:[Read;2]=[record,adapter::record];
    #[cfg(count)] {
        println!("arm,allocation_requests,requested_bytes,output_bytes");
        for (i,f) in funcs.iter().enumerate() {
            let before=memory::read();
            let value=black_box(f(black_box(&a),black_box(&kept))).unwrap();
            let after=memory::read();
            assert_eq!(reference,value);
            println!("{i},{},{},{}",after.0-before.0,after.1-before.1,value.len());
        }
        return;
    }
    println!("pair,rust_ns,k_ns,rust_control_ns,calls,output_bytes");
    for i in 0..22 {
        let mut samples=[0;3];
        for arm in [i%2,1-i%2,2] {
            let (elapsed,bytes)=sample(funcs[arm%2],&a,&kept,n);
            assert_eq!(bytes,n*reference.len());
            samples[arm]=elapsed;
        }
        if i>0 {println!("{i},{},{},{},{n},{}",samples[0],samples[1],samples[2],reference.len())}
    }
}

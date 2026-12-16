#[allow(dead_code)]
#[path="abi/sources.rs"]
mod k;
use std::{hint::black_box, time::Instant, path::Path};

#[inline(never)]
fn rust(ts:bool, cargo:bool, modules:u32, hatches:u32)->bool {
    ts || cargo || modules!=0 || hatches!=0
}
fn sample(f:impl Fn(bool,bool,u32,u32)->bool)->u128 {
    let start=Instant::now();
    let mut hits=0;
    for n in 0u32..160000 {
        hits+=black_box(f(black_box(n&1!=0),black_box(n&2!=0),black_box((n>>2)&1),black_box((n>>3)&1))) as usize;
    }
    assert_eq!(hits,150000);
    start.elapsed().as_nanos()
}
fn main(){
    let call=|a,b,c,d|k::cli_code_beside(a,b,c,d).unwrap();
    let path=Path::new("beside/app.contract");
    println!("pair,rust_ns_160k,k_ns_160k,repeat_ns_160k,shipping_ns_100");
    for i in 0..21 {
        let (r,k)=if i%2==0 {(sample(rust),sample(call))} else {let k=sample(call);(sample(rust),k)};
        let repeat=sample(rust);
        let t=Instant::now();
        for _ in 0..100 { black_box(contract::code_beside(black_box(path))); }
        println!("{i},{r},{k},{repeat},{}",t.elapsed().as_nanos());
    }
}

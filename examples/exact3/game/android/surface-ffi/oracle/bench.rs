// One million SDK parses with alternating 28 and 34
use std::ffi::CStr;
fn one(use_k:bool,i:u32)->u64 {
    let value=*black_box(if i&1==0 {b"28\0"}else{b"34\0"});
    if use_k {return k::as_sdk(&value).unwrap() as u64}
    let n=
// extract src/lib.rs |CStr::from_bytes_until_nul|}
    ;
    n as u64
}
mod k { include!(concat!(env!("PORT"),"/native/port.rs")); }
use std::hint::black_box;
fn main(){
    let use_k=std::env::args().nth(1).unwrap()=="k";
    let t=std::time::Instant::now();
    let mut total=0u64;
    for i in 0..1_000_000u32 {
        total=total.wrapping_add(black_box(one(use_k,black_box(i))));
    }
    println!("{} {total}",t.elapsed().as_nanos());
}

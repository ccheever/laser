use std::{hint::black_box, time::Instant};
#[allow(dead_code,unused_imports)] #[path="abi/unit.rs"] mod k;
#[derive(Clone, Copy)] enum Axis { Definite(f32), MinContent, MaxContent }
#[derive(Clone, Copy)] enum Space { Normal, Nowrap, Pre, PreLine, PreWrap }
use Axis::*;
use Space::*;
#[inline(never)]
fn rust(kind:u32,bits:u32,space:u32)->u32 {
    let width=match kind {0=>Definite(f32::from_bits(bits)),1=>MinContent,_=>MaxContent};
    let white=match space {0=>Normal,1=>Nowrap,2=>Pre,3=>PreLine,_=>PreWrap};
    let w:f32=match width { /* OFFER */ };
    w.to_bits()
}
#[inline(never)]
fn laser(kind:u32,bits:u32,space:u32)->u32 { k::apple_text_offer(kind,bits,space).unwrap() }
fn main(){
    let mode=std::env::args().nth(1).unwrap();
    let f=black_box(if mode=="k" {laser} else {rust});
    let mut sum=0u64;
    let start=Instant::now();
    for i in 0u32..1_000_000 {
        let bits=if i%7==0 {0x80000000} else {i.wrapping_mul(1664525)};
        sum+=f(i%3,bits,i%5) as u64;
    }
    println!("{} {}",start.elapsed().as_nanos(),black_box(sum));
}

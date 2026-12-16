// One million mood transitions, cycling all four input tags
#[derive(Clone,Copy,Default)]
// extract src/lib.rs |pub enum Mood|    pub fn lighting
}
fn one(use_k:bool,i:u32)->u64 {
    let n=i%4;
    if use_k {return k::ct_next(n).unwrap() as u64}
    [Mood::GoldenHour,Mood::Day,Mood::Twilight,Mood::Night][n as usize].next() as u64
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

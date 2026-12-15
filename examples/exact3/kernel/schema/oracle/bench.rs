use std::{hint::black_box,time::Instant};
mod k { include!(concat!(env!("S"),"/native/schema.rs")); }
fn main(){
    let mode=std::env::args().nth(1).unwrap();
    let mut seed=0x5ce2au32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); seed>>16};
    let inputs:Vec<_>=(0..4096).map(|_|(next()%4,next()%4,next()%3)).collect();
    let mut checksum=0u64;
    let start=Instant::now();
    for _ in 0..512 {
        for &(t,a,c) in black_box(&inputs) {
            let (t,a,c)=black_box((t,a,c));
            let yes=match mode.as_str(){
                "k"=>k::sc_is_alert(t,a,c).unwrap(),
                "rust"=>exact_schema::confirmation::is_alert(t as _,a as _,c as _),
                "control"=>false,
                _=>unreachable!(),
            };
            checksum+=black_box(yes) as u64;
        }
    }
    println!("{mode} {} {checksum}",start.elapsed().as_nanos());
}

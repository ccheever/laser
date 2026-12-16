use exact_apple_tool::launch::{schedule,Arm};
use std::{hint::black_box,time::Instant};
mod k { include!("abi/measure.rs"); }

fn paired() -> Vec<(usize,Arm)> {
    let count=2*(k::at_measure_rounds().unwrap()+1);
    (0..count).map(|i| {
        let packed=k::at_schedule(i).unwrap();
        ((packed>>1) as usize, if packed&1==0 {Arm::Core} else {Arm::Current})
    }).collect()
}

fn main() {
    assert_eq!(schedule(),paired());
    let k=std::env::args().nth(1).unwrap()=="K";
    let start=Instant::now();
    for _ in 0..100000 {
        black_box(if k {paired()} else {schedule()});
    }
    println!("{}",start.elapsed().as_nanos());
}

use exact_layout::{Budget, LayoutCheckpoints};
use std::{hint::black_box, time::Instant};
fn reference(n: u32, initial: u32) -> u64 {
    let mut b=Budget::new(initial);
    let c=LayoutCheckpoints::default();
    let mut count=0;
    for _ in 0..n {
        let mut t=std::pin::pin!(c.charge());
        if c.poll(t.as_mut(), &mut b).is_ready(){count+=1;}
    }
    (u64::from(b.remaining)<<32)|count
}
fn main() {
    let k=std::env::args().nth(1).unwrap()=="k";
    let start=Instant::now();
    let mut sum=0u64;
    for j in 0..256 {
        let n=black_box(8192);
        let credit=black_box(8000+j*3);
        let value=if k {jobs_k::ffi::la_jobs_bench(n,credit).unwrap()}else{reference(n,credit)};
        sum=sum.wrapping_add(black_box(value));
    }
    println!("{} {}",start.elapsed().as_nanos(),sum);
}

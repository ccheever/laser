use std::{hint::black_box, time::Instant};
include!(env!("BINDINGS"));
fn main() {
    let tags = rows();
    for i in 0..8 {
        assert_eq!(carrier(tags[i]).is_err() as i32, web_sources_carrier(i as u8).unwrap());
    }
    for round in 0..11 {
        let mut ns = [0u128;2];
        for j in 0..2 {
            let k = (round+j)%2;
            let mut sum=0;
            let start=Instant::now();
            for i in 0..800000 {
                let tag=black_box(i%8);
                sum+=if k==1 {
                    web_sources_carrier(tag as u8).unwrap()
                } else {
                    carrier(tags[tag]).is_err() as i32
                };
            }
            ns[k]=start.elapsed().as_nanos();
            assert_eq!(sum,100000);
        }
        println!("{} {}",ns[0],ns[1]);
    }
}

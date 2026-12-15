#[allow(unused, non_snake_case)]
mod k {include!(env!("LANE_ABI"));}
use std::hint::black_box;
fn main() {
    let use_k=std::env::args().nth(1).unwrap()=="K";
    let mut checksum=0_u64;
    let start=std::time::Instant::now();
    for index in 0..1_000_000_u32 {
        let i=black_box(index);
        let x=(if use_k { k::gb_scramble(i).unwrap() } else { exact_game_bench::scramble(i) }) as u64;
        checksum=checksum.wrapping_add(x);
    }
    println!("{} {checksum}",start.elapsed().as_nanos());
}

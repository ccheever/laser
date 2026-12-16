use exact_kernel_style::style::grid::GridTracks;
use std::{hint::black_box,time::Instant};
const INPUTS: [&str; 10] = [
    "none","auto 1fr","[a] repeat(3, [x] minmax(10px, 1fr) [y]) [b]",
    "repeat(auto-fit, minmax(80px, 1fr))","fit-content(23.125%) 2fr",
    "minmax(1rem,calc(20% + 2px))","[\\31 foo] 0 1e-2fr",
    "minmax(1fr, 10px)","repeat(10001, 1px)","[auto] 1px",
];
fn run(rounds: usize)->usize {
    let mut sum=0;
    for _ in 0..rounds {
        for s in INPUTS {
            if let Some(item)=GridTracks::parse(black_box(s)){
                sum+=black_box(item.css()).len()+item.storage_len()+usize::from(item.is_valid());
            }
        }
    }
    sum
}
fn main(){
    for s in INPUTS {
        println!("{:?}",GridTracks::parse(s).map(|v|(v.css().to_owned(),v.storage_len(),v.is_valid())));
    }
    black_box(run(500));
    let start=Instant::now();
    let sum=run(5000);
    println!("{} {} {}",start.elapsed().as_nanos(),sum,INPUTS.len()*5000);
}

use exact_kernel_style::style::{link_backdrop_filter, BackdropFilter};
use std::{hint::black_box, time::Instant};

const INPUTS: [&str; 7] = [
    "none",
    " blur(12px) saturate(114%) ",
    "saturate(1.8) blur(4px)",
    "saturate(0%)",
    "blur(-2px)",
    "blur(1px) blur(2px)",
    "saturate() brightness(2)",
];

fn evaluate(text: &str) -> Result<String, &'static str> {
    BackdropFilter::check(text).map(|filter| filter.css())
}

fn batch(n: usize) -> u64 {
    let mut sum = 0u64;
    for _ in 0..n {
        for text in INPUTS {
            sum += black_box(evaluate(black_box(text))).as_ref().map_or_else(|e| e.len(), String::len) as u64;
        }
    }
    sum
}

fn main() {
    link_backdrop_filter();
    for text in INPUTS {
        println!("{:?}", evaluate(text));
    }
    black_box(batch(1000));
    let start = Instant::now();
    let check = batch(20000);
    println!("{} {check}", start.elapsed().as_nanos());
}

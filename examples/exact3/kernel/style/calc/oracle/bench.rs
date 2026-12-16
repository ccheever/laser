use exact_kernel_style::style::calc::Comparison;
use std::{hint::black_box, time::Instant};

const INPUTS: [&str; 7] = [
    "min(17px, 53%)",
    "clamp(none, 20%, 3rem)",
    "max(1vw, 2cqi)",
    "calc((1rem + 2%) * 2)",
    "calc(1px +2%)",
    "calc(1px / 1px)",
    "max(10%, 3rem, 0px, -2rem)",
];

fn evaluate(text: &str) -> Option<String> {
    let c = Comparison::from_css(text)?;
    let mut css = String::new();
    c.css(&mut css);
    Some(css)
}

fn batch(n: usize) -> u64 {
    let mut sum = 0u64;
    for _ in 0..n {
        for text in INPUTS {
            let value = black_box(evaluate(black_box(text)));
            sum += value.as_ref().map_or(0, |s| s.len() as u64);
        }
    }
    sum
}

fn main() {
    for text in INPUTS {
        println!("{:?}", evaluate(text));
    }
    black_box(batch(1000));
    let start = Instant::now();
    let check = batch(20000);
    println!("{} {check}", start.elapsed().as_nanos());
}

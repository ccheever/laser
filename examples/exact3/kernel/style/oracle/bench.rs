use exact_kernel_style::position_try::PositionTryFallbacks;
use std::{hint::black_box, time::Instant};

const INPUTS: [&str; 7] = [
    "none",
    " FLIP-INLINE , flip-block, flip-inline flip-block ",
    "flip-start, flip-start flip-block,flip-block  Flip-Start",
    "flip-inline flip-start flip-block",
    "flip-block,",
    "flip-start flip-block flip-start",
    "flip-block,flip-inline,flip-start,flip-start flip-inline flip-block",
];

fn evaluate(text: &str) -> Option<String> {
    PositionTryFallbacks::parse(text).map(|value| value.css())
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

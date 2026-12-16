use exact_kernel_style::control::option_label;
use std::{hint::black_box, time::Instant};

const INPUTS: [&str; 7] = [
    "", "abc", "\t\n", " aa  bb cc\n", "\n\tA\rB\x0cC  ", "a\x0bb", "é  🔤\t界",
];

fn batch(rounds: usize) -> usize {
    let mut total = 0;
    for _ in 0..rounds {
        for s in INPUTS {
            total += black_box(option_label(black_box(s))).len();
        }
    }
    total
}

fn main() {
    for s in INPUTS {
        println!("{:?}", option_label(s));
    }
    black_box(batch(1000));
    let now = Instant::now();
    let sum = batch(20000);
    println!("{} {sum}", now.elapsed().as_nanos());
}

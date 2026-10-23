use exact_lexer::tokenize_all;
use std::{hint::black_box, time::Instant};

fn main() {
    let source = include_str!("../../fixtures/public/c01_indent.exact").repeat(1000);
    let iterations = 100;
    let start = Instant::now();
    let mut count = 0;
    for _ in 0..iterations {
        count += black_box(tokenize_all(black_box(&source)).unwrap()).len();
    }
    let elapsed = start.elapsed();
    println!(
        "{count} tokens in {elapsed:?}; {:.2} MiB/s",
        source.len() as f64 * iterations as f64 / elapsed.as_secs_f64() / 1048576.0
    );
}

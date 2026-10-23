use exact_lexer::{dump, tokenize_all};
use std::{hint::black_box, time::Instant};

const FIXTURES: [&str; 3] = [
    include_str!("../../fixtures/public/p05_strings_templates.exact"),
    include_str!("../../fixtures/public/p07_calls_members.exact"),
    include_str!("../../fixtures/public/p10_match_trailing_comma.exact"),
];

fn main() {
    let bytes: usize = FIXTURES.iter().map(|s| s.len()).sum();
    let iterations = 20_000;

    let start = Instant::now();
    let mut count = 0;
    for _ in 0..iterations {
        for src in FIXTURES {
            count += black_box(tokenize_all(black_box(src)).unwrap()).len();
        }
    }
    let elapsed = start.elapsed();
    println!(
        "lex:  {count} tokens in {elapsed:?}; {:.2} MiB/s",
        bytes as f64 * iterations as f64 / elapsed.as_secs_f64() / 1048576.0
    );

    let start = Instant::now();
    let mut count = 0;
    for _ in 0..iterations {
        for src in FIXTURES {
            count += black_box(dump(black_box(src))).len();
        }
    }
    let elapsed = start.elapsed();
    println!(
        "dump: {count} bytes out in {elapsed:?}; {:.2} MiB/s in",
        bytes as f64 * iterations as f64 / elapsed.as_secs_f64() / 1048576.0
    );
}

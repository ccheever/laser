use exact_lexer::{dump, tokenize_all};
use std::{hint::black_box, time::Instant};

// The sources of the public fixtures p05, p07 and p10, as tests/goldens.rs has them.
const FIXTURES: [&str; 3] = [
    "fn f(name: text, n: number): text = `hi ${name}! you have ${n + 1} items, \"quoted\" and ${`nested ${n}`}` \n",
    "fn f(xs: number[], s: text): number = xs.at(0).length + s.trim().length + max(a, 2) + xs.map(x => x * 2).filter(x => x > 1).length\n",
    "fn f(o: option<number>): number = match o { case some(v) => match v { case some(w) => w, case none => 1, }, case none => 0, }\n",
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

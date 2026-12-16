include!("abi/forma.rs");
include!("reference.rs");
use std::{hint::black_box, time::Instant};

fn decode(hex: &str) -> String {
    String::from_utf8(
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect(),
    )
    .unwrap()
}

fn main() {
    let rows: Vec<_> = include_str!("vectors.tsv")
        .lines()
        .map(|line| {
            let p: Vec<_> = line.split('\t').collect();
            (decode(p[1]), decode(p[2]), p[3] == "1", p[4] == "1")
        })
        .collect();
    let k = std::env::args().nth(1).unwrap() == "k";
    let now = Instant::now();
    for _ in 0..500 {
        for (s, n, b, m) in black_box(&rows) {
            let result = if k {
                (
                    cli_bare(s.as_bytes()).unwrap(),
                    cli_names(s.as_bytes(), n.as_bytes()).unwrap(),
                )
            } else {
                (bare(s), names(s, n))
            };
            assert_eq!(result, (*b, *m));
        }
    }
    println!("{}", now.elapsed().as_nanos());
}

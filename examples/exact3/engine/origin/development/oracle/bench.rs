use std::hint::black_box;
use std::time::Instant;
include!(concat!(env!("EOD_ABI"), "/development.rs"));

use ffi as k;
include!(concat!(env!("EOD_ABI"), "/requests.rs"));
include!("adapter/compare.rs");

fn decode(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn main() {
    let arm = std::env::args().nth(1).unwrap();
    let data = std::fs::read_to_string("vectors.tsv").unwrap();
    let pairs: Vec<_> = data
        .lines()
        .map(|s| s.split('\t').collect::<Vec<_>>())
        .filter(|r| r[0] == "pair")
        .map(|r| (decode(r[2]), decode(r[3]), r[4] == "true"))
        .collect();
    let check = |compare: fn(&[u8], &[u8]) -> bool| {
        let mut count = 0;
        let start = Instant::now();
        for _ in 0..100000 {
            for (a, b, expected) in &pairs {
                let same = compare(black_box(a), black_box(b));
                assert_eq!(same, *expected);
                count += usize::from(same);
            }
        }
        println!("{} {}", start.elapsed().as_nanos(), count);
    };
    match arm.as_str() {
        "rust" => check(|a, b| a == b),
        "k" => check(|a, b| match compare(a, b) {
            EOD_TABLE => true,
            EOD_CHANGED => false,
            tag => panic!("unexpected comparison tag {tag}"),
        }),
        _ => panic!("unknown implementation"),
    }
}

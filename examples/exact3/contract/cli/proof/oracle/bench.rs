use contract::lean::string;
use std::{hint::black_box, time::Instant};
#[path = "abi/proof.rs"]
mod k;
fn main() {
    let input = "x\t\\\r\n\"\u{7f}\u{01}水🔥".repeat(16);
    let mut output = vec![0; input.len() * 4 + 2];
    let expected = string(&input);
    let mut quote = |s: &str| {
        let n = k::cli_string(s.as_bytes(), &mut output).unwrap();
        assert!(n >= 0);
        black_box(&output[..n as usize]).to_owned()
    };
    assert_eq!(quote(&input), expected.as_bytes());
    println!(
        "mixed literals, 10000 owned results per sample, {} input bytes, {} output bytes, {} Rust capacity, {} extra K loan bytes",
        input.len(),
        expected.len(),
        expected.capacity(),
        input.len() * 4 + 2
    );
    for i in 0..7 {
        let mut pair = [0; 2];
        for j in [i % 2, 1 - i % 2] {
            let start = Instant::now();
            for _ in 0..10000 {
                if j == 0 {
                    black_box(string(black_box(&input)));
                } else {
                    black_box(quote(black_box(&input)));
                }
            }
            pair[j] = start.elapsed().as_nanos()
        }
        println!("Rust {} ns, K {} ns", pair[0], pair[1]);
    }
}

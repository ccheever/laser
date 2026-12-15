use std::{hint::black_box, time::Instant};
#[allow(dead_code)]
mod k {
    include!(env!("TREE_ABI"));
}
fn run(k: bool) -> (u128, u64) {
    let inputs = [
        ":active bg",
        ":hover ",
        ":focus-visible x y",
        ":checked w",
        ":disabled fg",
        "::placeholder color",
        ":focus x",
        "x",
        ":hover",
        "",
    ];
    let t = Instant::now();
    let mut sum = 0;
    for _ in 0..20000 {
        for s in black_box(inputs) {
            let at = if k {
                k::cs_state_of(s.as_bytes()).unwrap()
            } else {
                contract_syntax::state::state_of(s)
                    .map_or(u32::MAX, |(a, _)| u32::try_from(a.len()).unwrap() + 1)
            };
            sum += black_box(at) as u64;
        }
    }
    (t.elapsed().as_nanos(), sum)
}
fn main() {
    println!(
        "state_of 200000 calls per sample, borrowed UTF-8, no heap allocations in either body"
    );
    println!("round,rust_ns,k_ns,checksum");
    for i in 0..10 {
        let first = run(i % 2 == 1);
        let second = run(i % 2 == 0);
        let (r, k) = if i % 2 == 1 {
            (second, first)
        } else {
            (first, second)
        };
        assert_eq!(r.1, k.1);
        println!("{i},{},{},{}", r.0, k.0, r.1);
    }
}

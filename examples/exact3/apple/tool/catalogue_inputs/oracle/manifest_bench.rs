use sha2::{Digest, Sha256};
use std::{hint::black_box, time::Instant};

type Result<T> = std::result::Result<T, String>;
#[path = "adapter/bridge.rs"]
mod ci;
mod linked {
    use super::*;
    include!("adapter/manifest.rs");
}
mod stock {
    use super::*;
    include!(concat!(env!("W"), "/manifest_stock.rs"));
}

fn stock_hash(bytes: &[u8]) -> [u8; 32] {
    let mut hash = Sha256::new();
    stock::frame(&mut hash, stock::root_manifest_input(bytes).unwrap().as_bytes());
    hash.finalize().into()
}

fn linked_hash(bytes: &[u8]) -> [u8; 32] {
    let mut hash = ci::Stream::new();
    ci::frame(&mut hash, linked::root_manifest_input(bytes).unwrap().as_bytes());
    hash.finalize()
}

fn measure<T>(n: usize, input: &[u8], op: impl Fn(&[u8]) -> T) {
    let start = Instant::now();
    for _ in 0..n {
        black_box(op(black_box(input)));
    }
    println!("{}", start.elapsed().as_nanos());
}

fn main() {
    let input = std::fs::read(std::path::Path::new(env!("RUST_TREE")).join("Cargo.toml")).unwrap();
    let mut args = std::env::args().skip(1);
    let arm = args.next().unwrap();
    let n = args.next().unwrap().parse().unwrap();
    match arm.as_str() {
        "verify" => {
            let expected = stock::root_manifest_input(&input).unwrap();
            assert_eq!(linked::root_manifest_input(&input).unwrap(), expected);
            assert_eq!(stock_hash(&input), linked_hash(&input));
            println!("{} {}", input.len(), expected.len());
        }
        "stock" => measure(n, &input, |x| stock::root_manifest_input(x).unwrap()),
        "linked" => measure(n, &input, |x| linked::root_manifest_input(x).unwrap()),
        "stock_hash" => measure(n, &input, stock_hash),
        "linked_hash" => measure(n, &input, linked_hash),
        _ => panic!("unknown arm"),
    }
}

include!(concat!(env!("SEEDS_WORK"), "/abi/seeds.rs"));
use std::{
    fs,
    io::{self, Write},
};
fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let input = fs::read(&args[1]).unwrap();
    let registry = fs::read(&args[2]).unwrap();
    let mut dst = vec![0; input.len() + registry.len() + 128];
    let n = at_seed_registry_apply_to_source(&registry, b"swift", &input, b"", false, &mut dst)
        .unwrap();
    assert!(n >= 0 && n <= dst.len() as i64);
    io::stdout().write_all(&dst[..n as usize]).unwrap();
}

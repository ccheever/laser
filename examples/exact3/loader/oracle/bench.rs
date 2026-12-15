use std::{hint::black_box, time::Instant};
include!(concat!(env!("TMPDIR"), "/loader.rs"));
fn sample(k: bool, input: &[u8]) -> (u128, u64) {
    let start = Instant::now();
    let mut check = 0u64;
    for _ in 0..4096 {
        let b = black_box(input);
        let x = if k {
            loader_sha256_prefix_8(b).unwrap()
        } else {
            u64::from_le_bytes(exact_loader::exls::sha256_prefix_8(b))
        };
        check = check.wrapping_add(black_box(x));
    }
    (start.elapsed().as_nanos(), check)
}
fn main() {
    let data = [0x54; 1024];
    println!("prefix1024,round,rust_ns,k_ns,checksum");
    for i in 0..12 {
        let (a, b) = (sample(i % 2 == 1, &data), sample(i % 2 == 0, &data));
        let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        assert_eq!(r.1, k.1);
        println!("4096,{i},{},{},{}", r.0, k.0, r.1);
    }
    println!(
        "{}",
        std::fs::read_to_string("/proc/self/status")
            .unwrap()
            .lines()
            .find(|l| l.starts_with("VmHWM:"))
            .unwrap()
    );
}

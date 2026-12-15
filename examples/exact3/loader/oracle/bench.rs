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
    if let Some(arm) = std::env::args().nth(1) {
        let (_, checksum) = sample(arm == "k", &data);
        black_box(checksum);
        let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        let kib = status
            .lines()
            .find(|line| line.starts_with("VmHWM:"))
            .and_then(|line| line.split_ascii_whitespace().nth(1))
            .unwrap_or("unavailable");
        println!("{kib}");
        return;
    }
    let peak = |arm: &str| {
        let p = std::process::Command::new(std::env::current_exe().unwrap())
            .arg(arm)
            .output()
            .unwrap();
        assert!(p.status.success());
        String::from_utf8(p.stdout).unwrap().trim().to_owned()
    };
    let (rust_peak, k_peak) = (peak("rust"), peak("k"));
    println!("workload,iterations,round,rust_ns,k_ns,checksum,rust_peak_kib,k_peak_kib");
    for i in 0..12 {
        let (a, b) = (sample(i % 2 == 1, &data), sample(i % 2 == 0, &data));
        let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        assert_eq!(r.1, k.1);
        println!(
            "prefix1024,4096,{i},{},{},{},{rust_peak},{k_peak}",
            r.0, k.0, r.1
        );
    }
}

include!("abi/pt.rs");
use std::{hint::black_box, time::Instant};

fn measure(src: &[u8], k: bool) -> (u128, usize) {
    let start = Instant::now();
    let mut total = 0;
    for _ in 0..5000 {
        let v = if k {
            let mut buf = vec![0; src.len().div_ceil(3) * 4];
            let n = base_encode64(black_box(src), &mut buf).unwrap();
            assert_eq!(n as usize, buf.len());
            buf
        } else {
            exact_game_playtest::base64_encode(black_box(src)).into_bytes()
        };
        total += black_box(&v)[1031] as usize;
    }
    (start.elapsed().as_nanos(), total)
}
fn main() {
    let src: Vec<u8> = (0..4096).map(|i| i as u8).collect();
    if let Some(arm) = std::env::args().nth(1) {
        let (_, checksum) = measure(&src, arm == "k");
        let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        let peak = status
            .lines()
            .find(|line| line.starts_with("VmHWM:"))
            .and_then(|line| line.split_ascii_whitespace().nth(1))
            .unwrap_or("unavailable");
        println!("{arm},{checksum},{peak}");
        return;
    }
    let mut memory = String::from("arm,checksum,peak_rss_kib\n");
    for arm in ["rust", "k"] {
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .arg(arm)
            .output()
            .unwrap();
        assert!(child.status.success());
        memory.push_str(std::str::from_utf8(&child.stdout).unwrap());
    }
    std::fs::write("oracle/memory.csv", memory).unwrap();
    let want = exact_game_playtest::base64_encode(&src);
    let mut buf = vec![0; want.len()];
    assert_eq!(base_encode64(&src, &mut buf).unwrap() as usize, want.len());
    assert_eq!(want.as_bytes(), buf);
    println!("sample,rust_ns,k_ns,input_bytes,result_capacity");
    for i in 0..10 {
        let mut a = measure(&src, i % 2 == 1);
        let mut b = measure(&src, i % 2 == 0);
        if i % 2 == 1 {
            std::mem::swap(&mut a, &mut b);
        }
        assert_eq!(a.1, b.1);
        println!("{i},{},{},{},{}", a.0, b.0, src.len(), buf.capacity());
    }
}

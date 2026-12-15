mod k {
    include!(env!("APP_BINDINGS"));
}
use std::{hint::black_box, time::Instant};
fn main() {
    let arg = "αβγ needle 日本語 needle 😀needle".repeat(8);
    let buf = exact_vim::buffer::Buffer::from_text(&arg, None);
    let rust = || black_box(&buf).line_char_len(0) as u32;
    let laser = || k::vim_chars(black_box(arg.as_bytes())).unwrap();
    assert_eq!(rust(), laser());
    for i in 0..10 {
        let mut pair = [0; 2];
        for j in 0..2 {
            let arm = (i + j) % 2;
            let t = Instant::now();
            if arm == 0 {
                for _ in 0..10000 {
                    black_box(rust());
                }
            } else {
                for _ in 0..10000 {
                    black_box(laser());
                }
            }
            pair[arm] = t.elapsed().as_nanos();
        }
        println!("{i},{},{}", pair[0], pair[1]);
    }
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        println!(
            "{}",
            status
                .lines()
                .find(|l| l.starts_with("VmHWM"))
                .unwrap_or("")
        );
    }
}

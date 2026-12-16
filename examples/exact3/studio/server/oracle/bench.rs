use std::{hint::black_box, time::Instant};
mod k {
    include!("server.rs");
}
fn measure(names: &[&str], f: impl Fn(&str) -> bool) -> (u128, usize) {
    let start = Instant::now();
    let mut accepted = 0;
    for _ in 0..100000 {
        for name in names {
            accepted += black_box(f(black_box(name))) as usize;
        }
    }
    (start.elapsed().as_nanos(), accepted)
}
fn main() {
    let names = [
        "",
        ".",
        "..",
        "abc",
        "index.html",
        "static",
        "ok.js",
        "a/b",
        "a\\b",
        "à",
        "a\0",
        "...",
    ];
    if let Some(mode) = std::env::args().nth(1) {
        let result = match mode.as_str() {
            "rust" => measure(&names, is_safe_segment),
            "k" => measure(&names, |s| k::ss_segment(s.as_bytes()).unwrap()),
            _ => panic!("unknown workload"),
        };
        assert_eq!(result.1, 600000);
        return;
    }
    println!("round,rust_ns,k_ns,rust_control_ns,accepted");
    for round in 0..9 {
        let r = || measure(&names, is_safe_segment);
        let k = || measure(&names, |s| k::ss_segment(s.as_bytes()).unwrap());
        let (a, b) = if round % 2 == 0 {
            (r(), k())
        } else {
            let b = k();
            (r(), b)
        };
        let c = r();
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, c.1);
        println!("{round},{},{},{},{}", a.0, b.0, c.0, a.1);
    }
}

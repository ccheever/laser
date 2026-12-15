use exact_explore_engine::HostPolicy;
use std::{hint::black_box, time::Instant};
include!(env!("K_BINDINGS"));

fn parse(s: &str, k: bool) -> Result<u32, String> {
    if !k {
        return HostPolicy::parse(s).map(|p| p as u32);
    }
    let v = ffi::ee_policy(s.as_bytes()).unwrap();
    if v < 2 {
        return Ok(v);
    }
    let mut dst = [0; 32];
    let n = ffi::ee_policy_text(v, &mut dst).unwrap() as usize;
    Err(String::from_utf8(dst[..n].to_vec()).unwrap())
}
fn main() {
    let inputs = ["discard", "keep", "keep ", "Keep"];
    for s in inputs {
        assert_eq!(parse(s, true), parse(s, false))
    }
    let sample = |k| {
        let start = Instant::now();
        for _ in 0..100000 {
            for s in inputs {
                drop(black_box(parse(black_box(s), k)));
            }
        }
        start.elapsed().as_nanos()
    };
    println!("policy_400000,order,rust_ns,k_ns,control_rust_ns");
    for i in 0..10 {
        let a = sample(i % 2 == 1);
        let b = sample(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!(
            "{i},{},{r},{k},{}",
            if i % 2 == 0 { "RK" } else { "KR" },
            sample(false)
        );
    }
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        println!(
            "{}",
            status.lines().find(|s| s.starts_with("VmHWM:")).unwrap()
        );
    }
}

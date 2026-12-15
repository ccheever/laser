use exact_js_intl_catalogue::blob;
use std::{hint::black_box, time::Instant};

mod k {
    include!(env!("INTL_BINDINGS"));
}

fn render(bits: u64, use_k: bool) -> String {
    if use_k {
        let mut dst = [0; 660];
        let n = k::intl_scaled(bits, 2, 2, 2, &mut dst).unwrap();
        String::from_utf8(dst[..n as usize].to_vec()).unwrap()
    } else {
        f64_to_decimal_scaled(f64::from_bits(bits), 2, Some(2), Some(2))
            .unwrap()
            .to_string()
    }
}

fn main() {
    let inputs = [0.5_f64, 0.14, -0.1234, 0.005, 0.12001, 12., -0., 99.99995].map(f64::to_bits);
    for x in inputs {
        assert_eq!(render(x, true), render(x, false));
    }
    let measure = |k| {
        let t = Instant::now();
        for _ in 0..2500 {
            for x in inputs {
                black_box(render(black_box(x), k));
            }
        }
        t.elapsed().as_nanos()
    };
    println!("percent2_20000,order,rust_ns,k_ns,rust_control_ns");
    for i in 0..10 {
        let first = i % 2 == 1;
        let a = measure(first);
        let b = measure(!first);
        let c = measure(false);
        if i == 0 {
            continue;
        }
        let (r, k) = if first { (b, a) } else { (a, b) };
        println!("{i},{},{r},{k},{c}", if first { "KR" } else { "RK" });
    }
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    println!(
        "{}",
        status.lines().find(|s| s.starts_with("VmHWM")).unwrap()
    );
}

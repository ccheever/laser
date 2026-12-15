#[allow(dead_code)]
#[path = "abi/values.rs"]
mod k;
use std::hint::black_box;
include!("target.rs");
fn main() {
    let mut seed = 13091_u32;
    let mut input = Vec::new();
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let word = [
            "_blank", "_self", "_parent", "_top", "_unknown", "window-", "name", "_",
        ][(seed >> 29) as usize];
        let mut s = if i % 3 == 0 {
            format!("window-{seed}")
        } else {
            word.to_owned()
        };
        if i % 4 == 1 {
            s.push((seed as u8 & 127) as char);
        }
        if i % 5 == 2 {
            s.make_ascii_uppercase();
        }
        if i % 257 == 0 {
            s.push('字');
        }
        assert_eq!(
            target_literal(&s),
            k::cl_values_target_literal(s.as_bytes()).unwrap(),
            "{s:?}"
        );
        if i < 4096 {
            input.push(s);
        }
    }
    println!("generated 1000000");
    if std::env::args().nth(1).is_none() {
        return;
    }
    let sample = |laser: bool| {
        let start = std::time::Instant::now();
        let mut count = 0u32;
        for _ in 0..128 {
            for word in &input {
                let s = black_box(word.as_str());
                count += if laser {
                    k::cl_values_target_literal(s.as_bytes()).unwrap()
                } else {
                    target_literal(s)
                } as u32;
            }
        }
        (black_box(count), start.elapsed().as_nanos())
    };
    println!("pair,rust_ns,k_ns,admitted");
    for pair in 0..8 {
        let (rust, laser) = if pair % 2 == 0 {
            (sample(false), sample(true))
        } else {
            let l = sample(true);
            (sample(false), l)
        };
        assert_eq!(rust.0, laser.0);
        println!("{pair},{},{},{}", rust.1, laser.1, rust.0);
    }
}

use exact_core_http::Tokens;
use std::{hint::black_box, time::Instant};
fn sample(k: bool) -> u128 {
    let s = br#""\uD83D\uDE80\n\"\\""#;
    let start = Instant::now();
    for _ in 0..20000 {
        let mut bytes = black_box(s).iter().copied().peekable();
        let mut out = String::with_capacity(16);
        if k {
            let (mut state, mut raw, mut chunk) = ([0; 5], [0; 12], [0; 64]);
            loop {
                let c = bytes.peek().copied().map_or(256, u32::from);
                let code = port::http_string(c, 100, &mut state, &mut raw, &mut chunk).unwrap();
                if state[3] != 0 {
                    bytes.next();
                }
                if state[4] != 0 {
                    out.push_str(std::str::from_utf8(&chunk[..state[4] as usize]).unwrap());
                }
                if code != 0 {
                    assert_eq!(code, 1);
                    break;
                }
            }
        } else {
            Tokens::new(bytes, 100)
                .string(|s| {
                    out.push_str(s);
                    Ok(())
                })
                .unwrap()
        }
        assert_eq!(black_box(out.as_str()), "🚀\n\"\\");
    }
    start.elapsed().as_nanos()
}
fn main() {
    println!("round,rust_ns,k_ns,control_ns");
    for i in 0..17 {
        let (a, b) = if i % 2 == 0 {
            (sample(false), sample(true))
        } else {
            let b = sample(true);
            (sample(false), b)
        };
        let c = sample(false);
        if i >= 2 {
            println!("{i},{a},{b},{c}")
        }
    }
}

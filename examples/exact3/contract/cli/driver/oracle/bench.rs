mod k {
    include!(concat!(env!("TMPDIR"), "/abi/driver.rs"));
}
use std::{hint::black_box, time::Instant};

fn line(text: &str, n: usize) -> String {
    let mut v = vec![0; text.len() + 210];
    let len = k::cli_web_only_line(text.as_bytes(), n as u64, &mut v).unwrap();
    assert!(len >= 0);
    v.truncate(len as usize);
    String::from_utf8(v).unwrap()
}

fn main() {
    let inputs = [
        ("a:1:2 warning [item] text", 0),
        (
            "app.contract:32:17 warning [lower-symbol-platform] message",
            1,
        ),
        ("警告:4:3 warning [item] x", 25),
        ("no marker", usize::MAX),
    ];
    for (s, n) in inputs {
        assert_eq!(contract::web_only_line(s, n), line(s, n));
    }
    let time = |f: fn(&str, usize) -> String| {
        let start = Instant::now();
        for _ in 0..25000 {
            for (text, count) in inputs {
                black_box(f(black_box(text), black_box(count)));
            }
        }
        start.elapsed().as_nanos()
    };
    for j in 0..7 {
        let (a, b) = if j % 2 == 0 {
            (time(contract::web_only_line), time(line))
        } else {
            let k = time(line);
            (time(contract::web_only_line), k)
        };
        println!("web_only_line calls=100000 rust_ns={a} k_ns={b}");
    }
}

use std::time::Instant;

fn limit() {
    let edge = 1usize << 32;
    let mut bytes = vec![0; edge + 3];
    bytes[0] = b'x';
    bytes[edge - 2..].copy_from_slice(b"\nab\nc");
    let text = String::from_utf8(bytes).unwrap();
    let max = Some(1usize << 33);
    let expected = stock::rows(&text, max, false).collect::<Vec<_>>();
    assert_eq!(
        expected,
        [(0, "x", 1), (edge - 1, "ab", 2), (edge + 2, "c", 1)]
    );
    assert!(adapted::rows(&text, max, false).eq(expected.iter().copied()));
    println!("matched {} bytes, {expected:?}", text.len());
}

type Job = fn(&str) -> u64;
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if args.get(1).map(String::as_str) == Some("large") {
        return limit();
    }
    println!("name,bytes,round,rust_ns,k_ns,rust_control_ns,checksum");
    for (name, unit, stock, adapted) in [
        (
            "ascii",
            "a short word, a long one, a tab\tand spaces   \r\n",
            stock::wrap as Job,
            adapted::wrap as Job,
        ),
        (
            "mixed",
            "hello 👩‍💻  e\u{301} 🇬🇧 क्‍क\t界　abc  ",
            stock::wrap,
            adapted::wrap,
        ),
        ("queue", "", stock::replies, adapted::replies),
    ] {
        if args.len() > 1 && args[1] != name {
            continue;
        }
        let input = unit.repeat(16384);
        let run = |f: Job| {
            let t = Instant::now();
            let sum = f(std::hint::black_box(&input));
            (t.elapsed().as_nanos(), sum)
        };
        if let Some(side) = args.get(2) {
            let (_, sum) = run(match side.as_str() {
                "rust" => stock,
                "k" => adapted,
                _ => panic!(),
            });
            let status = std::fs::read_to_string("/proc/self/status").unwrap();
            let peak = status
                .lines()
                .find_map(|s| s.strip_prefix("VmHWM:"))
                .unwrap();
            println!(
                "{name},{side},{},{sum}",
                peak.split_whitespace().next().unwrap()
            );
            continue;
        }
        for i in 0..12 {
            let (a, b) = if i % 2 == 0 {
                (run(stock), run(adapted))
            } else {
                let b = run(adapted);
                (run(stock), b)
            };
            let c = run(stock);
            assert_eq!(a.1, b.1);
            assert_eq!(a.1, c.1);
            if i > 0 {
                println!("{name},{},{i},{},{},{},{}", input.len(), a.0, b.0, c.0, a.1);
            }
        }
    }
}

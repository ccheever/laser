#[cfg(not(harvest))]
#[path = "cv.rs"]
mod k;
use std::io::{self, BufRead};
#[cfg(not(harvest))]
use std::time::Instant;

#[cfg(harvest)]
pub fn run(reference: fn(&str) -> Option<String>) {
    for line in io::stdin().lock().lines() {
        println!(
            "{}",
            serde_json::to_string(&reference(&line.unwrap())).unwrap()
        );
    }
}
#[cfg(not(harvest))]
pub fn run(reference: fn(&str) -> Option<String>) {
    let args: Vec<_> = std::env::args().collect();
    let mut store = vec![0u32; 262144];
    let mut tmp = vec![0u8; 65536];
    let mut dst = vec![0u8; 65536];
    // A value constructed in Rust bypasses serde_json's input depth
    // budget. Exercise the adapter's typed entry independently from cv_run.
    if args.get(1).map(String::as_str) == Some("typed") {
        let mut cert: api::Certificate = serde_json::from_str(
            include_str!("cases.jsonl").lines().next().unwrap()
        ).unwrap();
        for _ in 0..70 {
            cert.root = api::CertNode::SafeArith(Vec::new(), Box::new(cert.root));
        }
        let bytes = serde_json::to_vec(&cert).unwrap();
        assert!(serde_json::from_slice::<api::Certificate>(&bytes).is_err());
        assert_eq!(k::cv_run(&bytes, &mut store, &mut tmp, &mut dst).unwrap(), 0);
        let n = k::cv_value(&bytes, &mut store, &mut tmp, &mut dst).unwrap();
        let validated = api::validate(&cert).unwrap();
        let expected = serde_json::to_vec(&(validated.obligation, validated.steps_checked)).unwrap();
        assert_eq!(n, expected.len() as u64 + 1, "cv_value result length");
        assert_eq!(&dst[..expected.len()], expected.as_slice());
        // Preserve the Rust input and answer for the mutation runner.
        println!("{}", String::from_utf8(bytes).unwrap());
        println!("{}", String::from_utf8(expected).unwrap());
        eprintln!("1 deep typed comparison");
        return;
    }
    let mut lines = 0;
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let data = line.as_bytes();
        if args.len() > 1 {
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..2000 {
                let value = if args[1] == "rust" {
                    reference(std::hint::black_box(&line)).unwrap()
                } else {
                    let n = k::cv_run(std::hint::black_box(data), &mut store, &mut tmp, &mut dst)
                        .unwrap();
                    String::from_utf8(dst[..n as usize - 1].to_owned()).unwrap()
                };
                checksum = checksum.wrapping_add(
                    value
                        .bytes()
                        .fold(0u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64)),
                );
            }
            let ns = start.elapsed().as_nanos();
            let status = std::fs::read_to_string("/proc/self/status").unwrap();
            let rss = status
                .lines()
                .find(|l| l.starts_with("VmHWM:"))
                .unwrap()
                .split_whitespace()
                .nth(1)
                .unwrap();
            println!("{ns} {rss} {checksum}");
            break;
        }
        let expected = reference(&line);
        assert!(matches!(
            k::cv_run(data, &mut [], &mut tmp, &mut dst),
            Ok(u64::MAX) | Ok(0)
        ));
        if let Some(ref answer) = expected {
            let cap = answer.len().saturating_sub(1);
            let n = k::cv_run(data, &mut store, &mut tmp, &mut dst[..cap]).unwrap();
            assert_eq!(n, answer.len() as u64 + 1, "short buffer: {line}");
        }
        let n = k::cv_run(data, &mut store, &mut tmp, &mut dst).expect(&line);
        let got = if n == 0 {
            None
        } else {
            Some(std::str::from_utf8(&dst[..n as usize - 1]).unwrap())
        };
        assert_eq!(got, expected.as_deref(), "case {lines}: {line}");
        println!("{}", serde_json::to_string(&expected).unwrap());
        lines += 1;
    }
    eprintln!("{lines} native comparisons");
}

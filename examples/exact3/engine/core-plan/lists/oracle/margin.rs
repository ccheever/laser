#[path = "original.rs"]
mod original;
include!("abi/lists.rs");
use std::{hint::black_box, time::Instant};

fn rust(s: &[u8], port: f64) -> Option<[u64; 6]> {
    let m = original::Margin::parse(std::str::from_utf8(s).ok()?)?;
    let [a, b, c, d] = m.words();
    let [x, y] = m.resolve(port);
    Some([a, b, c, d, x.to_bits(), y.to_bits()])
}
fn laser(s: &[u8], port: f64) -> Option<[u64; 6]> {
    let mut m = [0; 4];
    match cp_margin_parse(s, &mut m).unwrap() {
        1 => return None,
        0 => {}
        status => panic!("parse {status}"),
    }
    let mut r = [0; 2];
    assert_eq!(cp_margin_resolve(&m, port.to_bits(), &mut r), Ok(0));
    Some([m[0], m[1], m[2], m[3], r[0], r[1]])
}
fn sample(seed: &mut u64, n: usize) -> usize {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed >> 32) as usize % n
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let mut corpus = std::fs::read_to_string("inputs")
        .unwrap()
        .lines()
        .map(|s| s.as_bytes().to_vec())
        .collect::<Vec<_>>();
    corpus.extend(
        [
            "",
            " ",
            "x",
            "px",
            "%",
            "1",
            "1p",
            "1x",
            "1px 2px 3px",
            "1px 2",
            "3PX",
            "-0%",
            "+1.pX",
            ".5%",
            "1e2PX 0%",
            "-1px",
            "0.1px -2px",
            "1\x0b2px",
            "1px\u{a0}2px",
            "1px\t2px",
            "\r1px\x0c2%\n",
            "1e309px",
            "1e-9999px",
            "5e-324px",
            "1.7976931348623157e308%",
            "inf%",
            "NaNpx",
            "1e+px",
            "1.00000000000000011102230246251565404236316680908203125px",
            "1px 0px",
            "0% 12px",
            "%px",
            "2p%",
            "0.3%",
            "1px\0",
        ]
        .map(|s| s.as_bytes().to_vec()),
    );
    if mode == "rust" || mode == "k" {
        let f = if mode == "k" { laser } else { rust };
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..10000 {
            for s in &corpus {
                if let Some(a) = black_box(f)(black_box(s), 257.25) {
                    for v in a {
                        sum = sum.wrapping_mul(31).wrapping_add(v);
                    }
                }
            }
        }
        println!(
            "{} {sum} {}",
            start.elapsed().as_nanos(),
            corpus.len() * 10000
        );
        return;
    }
    let parts = [
        "", " ", "\r", "\x0c", "\x0b", "\t", "\n", "  ", "\u{a0}", "\0",
    ];
    let units = [
        "px", "Px", "pX", "PX", "%", "%", "px", "px", "", "p", " px", "%%",
    ];
    let num = [
        "0", "-0", "+0", "-1", "1.125", "1e-4", ".5", "-0.00", "NaN", "Inf", "0x1", "1.", "1e309",
        "2e-323", "1e", "-1e-888", "", "∞", "1.2.3",
    ];
    let mut seed = 8876;
    let mut rejected = 0;
    for i in 0..if mode == "vectors" { 96 } else { 1000000 } {
        let mut s = vec![];
        if i < corpus.len() {
            s = corpus[i].clone();
        } else {
            let count = 1 + sample(&mut seed, 3);
            for _ in 0..count {
                if sample(&mut seed, 3) != 0 {
                    s.extend(parts[sample(&mut seed, parts.len())].as_bytes());
                }
                if sample(&mut seed, 2) == 0 {
                    s.extend(num[sample(&mut seed, num.len())].as_bytes());
                } else {
                    s.extend(
                        format!(
                            "{}.{}e{}",
                            seed,
                            sample(&mut seed.clone(), 9999),
                            sample(&mut seed.clone(), 640) as i32 - 340
                        )
                        .as_bytes(),
                    );
                }
                s.extend(units[sample(&mut seed, units.len())].as_bytes());
                if sample(&mut seed, 13) == 0 {
                    s.push(sample(&mut seed, 256) as u8);
                }
            }
        }
        let port = [0., -0., 123.25, 512., 1e150, 17.1][i % 6];
        let r = rust(&s, port);
        if r.is_none() {
            rejected += 1;
        }
        if mode == "vectors" {
            for c in s {
                print!("{c:02x}");
            }
            print!("\t{}", port.to_bits());
            if let Some(row) = r {
                for v in row {
                    print!("\t{v}");
                }
            }
            println!();
        } else {
            assert_eq!(r, laser(&s, port), "{i} {s:?} {port}");
        }
    }
    if mode != "vectors" {
        println!("1000000 {rejected}");
    }
}

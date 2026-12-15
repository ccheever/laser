include!("reference.rs");
include!("abi/emit.rs");
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let mut words = vec![
        "",
        ".-.",
        "09",
        "0A",
        "9Z",
        "iD3Card",
        "É.ß-ǅ",
        "İ-i",
        "a.Σ",
        "𐐀𐐨",
        "ﬃ",
        "aB-C_d",
        "param.hash.MapCard.pin",
    ];
    let fixture = include_str!("fixture.rs");
    for line in fixture.split("\\n") {
        if let Some((key, _)) = line.trim().split_once(" = ") {
            if !key.is_empty() && !key.contains(' ') {
                words.push(key);
            }
        }
    }
    let mut seed = 0xc0ffeeu32;
    let alphabet = ['a', 'Z', '-', '.', '2', 'Σ', 'İ', 'ñ', 'ß', '𐐀', '🦀', '_'];
    let generated: Vec<String> = (0..64)
        .map(|i| {
            (0..i % 19)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    alphabet[(seed >> 16) as usize % alphabet.len()]
                })
                .collect()
        })
        .collect();
    words.extend(generated.iter().map(String::as_str));
    words.sort_unstable();
    words.dedup();
    match std::env::args().nth(1).as_deref() {
        Some("bench") => {
            for (label, reference, native) in [
                (
                    "camel",
                    camel as fn(&str) -> String,
                    ffi::cli_camel as fn(&[u8], &mut [u8]) -> _,
                ),
                ("screaming", screaming, ffi::cli_screaming),
            ] {
                let produce = |word: &str, k: bool| {
                    if !k {
                        return reference(word).into_bytes();
                    }
                    let mut dst = vec![0; word.len() * 4 + 1];
                    let n = native(word.as_bytes(), &mut dst).unwrap();
                    assert!(n >= 0);
                    dst.truncate(n as usize);
                    dst
                };
                let mut capacity = [0; 2];
                let mut peak = [0; 2];
                for w in &words {
                    let outputs = [produce(w, false), produce(w, true)];
                    assert_eq!(outputs[0], outputs[1]);
                    for (arm, v) in outputs.iter().enumerate() {
                        capacity[arm] += v.capacity();
                        peak[arm] = peak[arm].max(v.capacity());
                    }
                }
                println!(
                    "capacity {label} {} {} {} {}",
                    capacity[0], capacity[1], peak[0], peak[1]
                );
                for round in 0..15 {
                    for arm in [round % 2, 1 - round % 2, 2] {
                        let mut total = 0;
                        let start = Instant::now();
                        for _ in 0..500 {
                            for word in &words {
                                total += black_box(produce(black_box(word), arm == 1)).len();
                            }
                        }
                        println!(
                            "{label} {round} {} {} {total}",
                            ["rust", "k", "control"][arm],
                            start.elapsed().as_nanos()
                        );
                    }
                }
            }
        }
        Some("sweep") => {
            let mut dst = [0u8; 64];
            let mut n = 0;
            for c in (0..=0x10ffff).filter_map(char::from_u32) {
                let input = format!("a{c}Z-.{c}2{c}");
                for (expected, actual) in [
                    (camel(&input), ffi::cli_camel as fn(&[u8], &mut [u8]) -> _),
                    (screaming(&input), ffi::cli_screaming),
                ] {
                    let len = actual(input.as_bytes(), &mut dst).unwrap();
                    assert_eq!(len, expected.len() as i64, "{input:?}");
                    assert_eq!(&dst[..len as usize], expected.as_bytes(), "{input:?}");
                }
                n += 1;
            }
            println!("{n} inputs per mapping");
        }
        _ => {
            for name in words {
                for value in [name.to_string(), camel(name), screaming(name)] {
                    for b in value.bytes() {
                        print!("{b:02x}");
                    }
                    print!(" ");
                }
                println!();
            }
        }
    }
}

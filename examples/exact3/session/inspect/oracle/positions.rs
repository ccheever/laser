use std::hint::black_box;
use std::io::{self, BufRead};
use std::time::Instant;
include!("reference.rs");
include!("inspect.rs");

type Fields = [u32; 4];

fn reference(raw: &[u8], reverse: bool) -> Fields {
    let Ok(s) = std::str::from_utf8(raw) else {
        return [0; 4];
    };
    if reverse {
        if let Some((col, line, file)) = provenance(s) {
            return [2, file.len() as u32, line, col];
        }
    } else if let Some(p) = position(s) {
        return [
            1 + p.col.is_some() as u32,
            p.file.len() as u32,
            p.line,
            p.col.unwrap_or(0),
        ];
    }
    [0; 4]
}

fn laser(raw: &[u8], reverse: bool) -> Fields {
    let p = if reverse {
        ffi::ses_provenance(raw)
    } else {
        ffi::ses_lookup(raw)
    }
    .unwrap();
    [p.kind, p.file, p.line, p.col]
}

fn fuzz() {
    let mut x = 0x387be09du32;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x
    };
    let parts = [
        "",
        "0",
        ":",
        "+",
        "-",
        "9",
        "4294967295",
        "4294967296",
        "0:0",
        "010",
        "a\n",
        "\0",
        "π",
        "a.contract",
        " ",
    ];
    let mut count = 0;
    for i in 0..1_000_000 {
        let mut bytes = vec![];
        for _ in 0..next() % 7 {
            bytes.extend_from_slice(parts[next() as usize % parts.len()].as_bytes());
        }
        if i % 4 == 0 {
            bytes.push((i / 4) as u8);
        }
        for _ in 0..next() % 4 {
            bytes.push(b':');
            if next() % 2 == 0 {
                bytes.push(b'+');
            }
            bytes.extend_from_slice(next().to_string().as_bytes());
        }
        if i % 8192 == 0 {
            bytes.extend_from_slice(&[b'0'; 1024]);
        }
        for rev in [false, true] {
            assert_eq!(
                laser(&bytes, rev),
                reference(&bytes, rev),
                "case {i} {bytes:?} reverse {rev}"
            );
        }
        count += 1;
    }
    println!("{count}");
}

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    if mode == "fuzz" {
        return fuzz();
    }
    let inputs: Vec<_> = io::stdin()
        .lock()
        .lines()
        .map(|s| s.unwrap().into_bytes())
        .collect();
    if mode == "vectors" {
        for s in &inputs {
            for rev in [false, true] {
                let p = reference(s, rev);
                assert_eq!(p, laser(s, rev), "{s:?}");
                println!("{p:?}");
            }
        }
        return;
    }
    let f: fn(&[u8], bool) -> Fields = if mode == "rust" { reference } else { laser };
    let start = Instant::now();
    let mut sum = 0u64;
    for _ in 0..5000 {
        for s in &inputs {
            for rev in [false, true] {
                for n in black_box(f(black_box(s), rev)) {
                    sum = sum.wrapping_add(n as u64);
                }
            }
        }
    }
    println!("{} {sum}", start.elapsed().as_nanos());
}

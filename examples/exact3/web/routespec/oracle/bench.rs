include!("split_item.rs");
include!("abi/webjoined.rs");

use std::{hint::black_box, time::Instant};

fn measure(k: bool, inputs: &[(&str, bool)], count: usize) -> (u128, usize) {
    let now = Instant::now();
    let mut checksum = 0;
    for i in 0..count {
        let (s, f) = black_box(inputs[i % inputs.len()]);
        if k {
            let mut v = vec![0; 2 * (1 + s.len())];
            let n = web_routespec_split(s.as_bytes(), f as u8, &mut v).unwrap();
            assert!(n >= 0);
            for p in v[..2 * n as usize].chunks_exact(2) {
                checksum += p[0] as usize + p[1] as usize;
            }
        } else {
            let parts = split_parts(s, f);
            for part in parts {
                checksum += part.as_ptr() as usize - s.as_ptr() as usize + part.len();
            }
        }
    }
    (now.elapsed().as_nanos(), black_box(checksum))
}

fn main() {
    let inputs = [
        ("/", false),
        ("/items/:id/:offset", false),
        ("/a//", false),
        ("///é/notes/:n", false),
        ("/fallback", true),
        ("", false),
    ];
    if let Some(arm) = std::env::args().nth(1) {
        let (_, hash) = measure(arm == "k", &inputs, 120000);
        println!("{hash}");
        return;
    }
    println!("split_parts 120000 calls per arm, ns, alternating first arm");
    for i in 0..6 {
        let (a, x) = measure(i % 2 == 1, &inputs, 120000);
        let (b, y) = measure(i % 2 == 0, &inputs, 120000);
        assert_eq!(x, y);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("rust={r} k={k} checksum={x}");
    }
    let mut seed = 1212u64;
    let mut bytes = [0; 64];
    let mut spans = [0; 130];
    let mut matched = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let n = (seed >> 32) as usize % 65;
        for c in &mut bytes[..n] {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            *c = if i % 3 == 0 {
                (seed >> 32) as u8
            } else {
                b"/:ab/.\0\n"[(seed >> 32) as usize % 8]
            };
        }
        let s = &bytes[..n];
        let f = i % 5 == 0;
        let k = web_routespec_split(s, f as u8, &mut spans).unwrap();
        if let Ok(pattern) = std::str::from_utf8(s) {
            let r = split_parts(pattern, f);
            assert_eq!(k, r.len() as i64, "{s:?}");
            for (j, p) in r.iter().enumerate() {
                assert_eq!(
                    &spans[2 * j..2 * j + 2],
                    &[
                        (p.as_ptr() as usize - s.as_ptr() as usize) as u32,
                        p.len() as u32
                    ],
                    "{s:?}"
                );
            }
        } else {
            assert_eq!(k, -2, "{s:?}");
        }
        matched += 1;
    }
    println!("{matched} generated splits matched");
}

include!("webnodes.rs");
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let mut corpus = vec!["", " ", "NoOpEnEr", "noopener noopener", "é 未", "\u{b}",
        "a\tB\n\r\x0cnoopeneR  ", "_exact_reuse", "_exact_auto", "_exact_new",
        "_exact_neW", "noopener!", "_blank", "Xnoopener", "noOpEnEr\x00"];
    for line in include_str!(env!("WINDOW_TEST")).lines() {
        if let Some((_, tail)) = line.split_once(" rel=\"") {
            corpus.push(tail.split_once('"').unwrap().0);
        }
    }
    let mut seed = 419u32;
    let mut random = vec![];
    for size in 0..40 {
        let mut s = String::new();
        for _ in 0..size {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(b"a nOt\t\r\n\x0cP"[(seed as usize >> 16) % 10] as char);
        }
        random.push(s);
    }
    corpus.extend(random.iter().map(String::as_str));
    let mode = std::env::args().nth(1).unwrap();
    let mut buf = [0; 256];
    if mode == "vectors" {
        for s in corpus {
            for (kind, result) in [("window", exact_link_window(s).unwrap_or("").to_string()),
                                   ("noopener", merge_noopener(Some(s)))] {
                let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
                println!("{kind}\t{}\t{}",hex(s),hex(&result));
            }
        }
        return;
    }
    let start = Instant::now();
    let mut check = 0u64;
    for _ in 0..1000 {
        for s in &corpus {
            let owned;
            let value = if mode == "rust" {
                owned = merge_noopener(Some(black_box(s)));
                owned.as_bytes()
            } else {
                let n = ffi::web_nodes_noopener(black_box(s.as_bytes()), &mut buf).unwrap();
                &buf[..n as usize]
            };
            for &b in black_box(value) { check = check.wrapping_mul(31).wrapping_add(b.into()); }
        }
    }
    println!("{} {} {}", start.elapsed().as_nanos(), check, corpus.len()*1000);
}

use contract_syntax::{inline::calls::shown, parse};
use std::{hint::black_box, time::Instant};
fn main() {
    let file = parse(include_str!("actions.txt")).unwrap();
    let mut names: Vec<String> = file.components[0]
        .actions
        .iter()
        .map(|a| a.name.clone())
        .collect();
    names.extend(["", "#", "a#", "#first", "é中#3#4", "x@b2", "a\0#"].map(String::from));
    let mut seed = 723u32;
    for i in 0..24 {
        names.push(
            (0..i)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    char::from(b"a#BC@de0"[(seed >> 29) as usize])
                })
                .collect(),
        );
    }
    if std::env::args().len() == 1 {
        for n in names {
            println!(
                "{}|{}",
                shown(&n).len(),
                n.as_bytes()
                    .iter()
                    .map(|v| format!("{v:02x}"))
                    .collect::<String>()
            );
        }
        return;
    }
    let run = |k: bool| {
        let start = Instant::now();
        let mut sum = 0;
        for _ in 0..10000 {
            for n in &names {
                let n = black_box(n.as_str());
                sum += if k {
                    su::cs_su_shown(n.as_bytes()).unwrap() as usize
                } else {
                    shown(n).len()
                };
            }
        }
        (start.elapsed().as_nanos(), black_box(sum))
    };
    println!(
        "shown,{} calls per sample,{} input bytes,0 heap bytes per call",
        names.len() * 10000,
        names.iter().map(String::len).sum::<usize>()
    );
    println!("rust_ns,k_ns,rust_control_ns,checksum");
    for i in 0..9 {
        let a = run(i % 2 == 1);
        let b = run(i % 2 == 0);
        let c = run(false);
        assert_eq!(a.1, b.1);
        assert_eq!(b.1, c.1);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("{},{},{},{}", r.0, k.0, c.0, c.1);
    }
}

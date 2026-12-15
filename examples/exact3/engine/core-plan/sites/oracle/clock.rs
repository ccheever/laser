include!("original.rs");
mod k {
    include!("abi/query.rs");
}
fn main() {
    let mut cases = vec![
        "", "09:1", "12:340", "00:00", "23:59", "24:00", "29:59", "30:00", "10:60", "12;05",
        "/0:00", "0/:00", "0::00", "00:/0", "00:0/", "00:0:", "é:01",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    let mut seed = 41_u32;
    for _ in 0..96 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(format!("{:02}:{:02}", seed % 32, (seed >> 9) % 71));
    }
    let stock = |s: &str| clock_minutes(s).map_or(u32::MAX, u32::from);
    if std::env::args().len() == 1 {
        for s in &cases {
            println!("{}\t{}", s, stock(s));
        }
        return;
    }
    use std::{hint::black_box, time::Instant};
    let mut reference = None;
    for round in 0..9 {
        for run in 0..3 {
            let which = (round + run) % 3;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..4000 {
                for s in &cases {
                    let s = black_box(s.as_str());
                    let value = if which == 1 {
                        k::cp_clock_minutes(s.as_bytes()).unwrap()
                    } else {
                        stock(s)
                    };
                    checksum += black_box(value) as u64;
                }
            }
            let ns = start.elapsed().as_nanos();
            assert_eq!(checksum, *reference.get_or_insert(checksum));
            println!(
                "clock-mixed\t{round}\t{}\t{ns}\t{checksum}",
                ["Rust", "K", "Rust-control"][which]
            );
        }
    }
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        if let Some(line) = status.lines().find(|line| line.starts_with("VmHWM:")) {
            println!("# joint clock process {line}");
        }
    }
}

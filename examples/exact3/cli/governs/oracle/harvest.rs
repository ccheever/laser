use exact_governs::cite::scan;
use serde_json::json;
use std::hint::black_box;

fn spans(text: &str) -> Vec<u32> {
    scan(text)
        .iter()
        .flat_map(|c| {
            [
                c.start as u32,
                c.end as u32,
                (c.end + c.section.as_ref().map_or(0, |s| s.len() + 1)) as u32,
            ]
        })
        .collect()
}

fn inputs() -> Vec<String> {
    let source = include_str!(concat!(env!("LANE_ROOT"), "/rust/cli/governs/src/cite.rs"));
    let mut cases: Vec<String> = source
        .split("#[cfg(test)]")
        .last()
        .unwrap()
        .lines()
        .filter_map(|line| line.split('"').nth(1))
        .filter(|s| s.contains("LLP "))
        .map(String::from)
        .collect();
    assert_eq!(cases.len(), 8);
    cases.extend(
        [
            "",
            "LLP ",
            "_LLP 0000",
            "éLLP 9999 or 1122.1234",
            "LLP 0000 step 2.0",
            "LLP 0111 AB2a",
            "LLP 0010 §3...",
            "LLP 1999.111.222 or 0909 AA12",
        ]
        .map(String::from),
    );
    let mut seed = 0x5eed_u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(format!(
            "LLP {:04}.{:03} {}",
            seed % 10000,
            (seed >> 10) % 1000,
            ["A2", "step 42.", "§7a", "and 1111", "X", "EE3", "or 6666", "ZZZ0"]
                [(seed >> 29) as usize]
        ));
    }
    cases
}

#[cfg(bench)]
include!(concat!(env!("LANE_ROOT"), "/scratch/abi/gv.rs"));

fn main() {
    #[cfg(bench)]
    {
        let data = inputs().join("\n").repeat(8);
        let expected = spans(&data);
        let use_k = std::env::args().nth(1).unwrap() == "K";
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            let got = if use_k {
                let mut dst = vec![0; data.len()];
                let n = gv_scan(black_box(data.as_bytes()), &mut dst).unwrap();
                dst.truncate(n as usize);
                dst
            } else {
                spans(black_box(&data))
            };
            assert_eq!(got, expected);
        }
        println!("{}", start.elapsed().as_nanos());
    }
    #[cfg(not(bench))]
    for text in inputs() {
        println!("{}", json!(["scan", text, spans(&text)]));
    }
}

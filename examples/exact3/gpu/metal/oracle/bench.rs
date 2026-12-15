use super::*;
use std::hint::black_box;

#[allow(unsafe_code, unused_imports, dead_code)]
mod k {
    include!(concat!(env!("GM_WORK"), "/abi/ticks.rs"));
}

#[test]
fn paired_ticks() {
    let rows: Vec<[u64; 7]> = include_str!(concat!(env!("GM_WORK"), "/ticks.tsv"))
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|v| v.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect();
    let use_k = std::env::var("GM_LANG").unwrap() == "K";
    let convert = |[a, b, c, d, e, f, _]: [u64; 7]| {
        if use_k {
            k::gm_convert_ticks(a, b, c, d, e, f).unwrap()
        } else {
            timestamps::convert_ticks(a, b, (c, d), (e, f)).unwrap_or(u64::MAX)
        }
    };
    for row in &rows {
        assert_eq!(convert(*row), row[6]);
    }
    let mut sum = 0u64;
    let start = std::time::Instant::now();
    for _ in 0..10000 {
        for row in &rows {
            sum = sum.rotate_left(7) ^ black_box(convert(black_box(*row)));
        }
    }
    let elapsed = start.elapsed().as_nanos();
    println!("sample {} {} {}", rows.len() * 10000, sum, elapsed);
}

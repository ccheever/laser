use exact_kernel_style::timeline::*;
use std::{hint::black_box, time::Instant};

const CASES: &[(u8, &str)] = &[
    (0, "--dismiss inline"),
    (0, "none x"),
    (1, "view(10px x)"),
    (1, "scroll(self inline)"),
    (1, " -exact-clock( Pending ) "),
    (1, "view(1px x 2px)"),
    (2, "--a,--b,--a"),
    (2, "--a,"),
    (3, " --cols "),
    (3, "cols"),
    (4, "ENTRY-CROSSING 20px exit-crossing"),
    (4, "1em"),
    (5, "auto 20%"),
    (5, "1px 2px 3px"),
];
const RANGES: &[&str] = &["normal", "exit entry", "contain 50%", "exit -100% exit 0%"];

fn parse(mode: u8, s: &str) -> Option<String> {
    Some(match mode {
        0 => DragTimeline::parse(s)?.css(),
        1 => AnimationTimeline::parse(s)?.css(),
        2 => TimelineScope::parse(s)?.css(),
        3 => TimelineName::parse(s)?.css(),
        4 => AnimationRange::parse(s)?.css(),
        5 => ViewTimelineInset::parse(s)?.css(),
        _ => unreachable!(),
    })
}

fn place(range: AnimationRange) -> [u64; 2] {
    range
        .place([100., 300.], |key| match key {
            RangeName::Exit => Some([250., 300.]),
            RangeName::Entry => Some([100., 150.]),
            _ => None,
        })
        .map(f64::to_bits)
}

fn measure(rounds: usize, calls: usize, batch: impl Fn() -> u64) {
    for _ in 0..1000 {
        black_box(batch());
    }
    let start = Instant::now();
    let mut sum = 0u64;
    for _ in 0..rounds {
        sum = sum.wrapping_add(black_box(batch()));
    }
    println!(
        "{} {} {} {sum}",
        calls * 1000,
        calls * rounds,
        start.elapsed().as_nanos()
    );
}

fn main() {
    link();
    match std::env::args().nth(1).unwrap().as_str() {
        "place" => {
            let values: Vec<_> = RANGES
                .iter()
                .map(|s| AnimationRange::parse(s).unwrap())
                .collect();
            for &v in &values {
                println!("{:?}", place(v));
            }
            measure(2_000_000, values.len(), || {
                values.iter().fold(0u64, |sum, &v| {
                    let [a, b] = black_box(place(black_box(v)));
                    sum.rotate_left(1) ^ a ^ b.rotate_left(17)
                })
            });
        }
        "parse" => {
            for &(mode, s) in CASES {
                println!("{:?}", parse(mode, s));
            }
            measure(80_000, CASES.len(), || {
                CASES
                    .iter()
                    .map(|&case| {
                        let (mode, s) = black_box(case);
                        black_box(parse(mode, s)).map_or(0, |t| t.len() as u64)
                    })
                    .sum()
            });
        }
        _ => unreachable!(),
    }
}

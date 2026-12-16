include!("predicate.rs");
#[path = "session.rs"]
mod k;
use std::{hint::black_box, time::Instant};

fn main() {
    let rows: Vec<_> = include_str!("layout.tsv")
        .lines()
        .map(|s| {
            let mut fields = s.split_whitespace();
            let pair = fields.next().unwrap() == "true";
            let mut word = || fields.next().unwrap().parse::<u64>().unwrap();
            (
                pair,
                word() as u32,
                word() as u32,
                f64::from_bits(word()),
                f64::from_bits(word()),
                f64::from_bits(word()),
                f64::from_bits(word()),
            )
        })
        .filter(|&(p, n, c, ..)| n == 1 + p as u32 && c != 3)
        .collect();
    let sample = |laser: bool| {
        let begin = Instant::now();
        let mut sum = 0u64;
        for _ in 0..10000 {
            for &(p, n, c, a, b, e, w) in black_box(&rows) {
                let r = if laser {
                    k::ses_driver_layout(p, n, c, a, b, e, w).unwrap()
                } else {
                    reference(p, n, c, a, b, e, w).unwrap()
                };
                sum += black_box(r) as u64;
            }
        }
        (begin.elapsed().as_nanos(), sum)
    };
    println!(
        "{} {}",
        rows.len() * 10000,
        rows.len() * std::mem::size_of_val(&rows[0])
    );
    for i in 0..12 {
        let (a, b) = if i % 2 == 0 {
            (sample(false), sample(true))
        } else {
            let b = sample(true);
            (sample(false), b)
        };
        assert_eq!(a.1, b.1);
        let control = sample(false);
        assert_eq!(control.1, a.1);
        if i != 0 {
            println!("{} {} {} {}", a.0, b.0, control.0, a.1);
        }
    }
}

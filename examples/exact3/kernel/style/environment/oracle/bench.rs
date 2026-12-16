use exact_kernel_style::{
    style::{cells, env},
    Dimension, Env, Rect,
};
use std::{hint::black_box, time::Instant};

fn evaluate(s: &str, e: &Env) -> u32 {
    let v = e.with_insets(3., 6., 9., 12.).with_cell_spaces(true);
    match env::parse(s) {
        Ok(Some(d)) => match d.spaced(&v, cells::COLUMN) {
            Dimension::Points(p) => p.to_bits(),
            _ => 1,
        },
        Ok(None) => cells::parse(s).map_or(2, f32::to_bits),
        Err(r) => 3 + r as u32,
    }
}
fn main() {
    env::link();
    let e = Env::default().with_segments(2, 1, vec![Rect::new(1., 2., 3., 4.); 2]);
    let inputs = [
        "env(safe-area-inset-left)",
        "env(viewport-segment-right 1 0)",
        "env(-exact-layout-margins-inset-top)",
        "env(viewport-segment-height +16 0)",
        "env(viewport-segment-bottom 1 1)",
        "1.5lh",
        "-.25ch",
    ];
    for s in inputs {
        println!("{}", evaluate(s, &e));
    }
    let batch = |n| {
        let mut sum = 0u64;
        for _ in 0..n {
            for s in inputs {
                sum += black_box(evaluate(black_box(s), black_box(&e))) as u64;
            }
        }
        sum
    };
    let (warmup, rounds) = (1000, 20000);
    black_box(batch(warmup));
    let now = Instant::now();
    let sum = batch(rounds);
    let n = inputs.len();
    println!(
        "{} {sum} {n} {} {}",
        now.elapsed().as_nanos(),
        n * warmup,
        n * rounds
    );
}

use exact_kernel_style::{clip::ClipPath, corner::CornerShape, ShapeOutside};
use std::{hint::black_box, time::Instant};

const INPUTS: &[(u8, &str)] = &[
    (0, "round -exact-continuous"),
    (0, "superellipse(2.75) bevel notch"),
    (0, "superellipse(nan)"),
    (1, "ellipse(2px farthest-side at 25% 7)"),
    (1, "polygon(evenodd,0 0,10 1,3 4)"),
    (1, "inset(5% round -1)"),
    (2, "url('#crop')"),
    (2, "path(evenodd, 'M1 2 Q 3 4 5 6 Z')"),
    (2, "circle(at center)"),
    (2, "path('M0 0Z 1')"),
];

fn evaluate((tag, s): (u8, &str)) -> Option<String> {
    match tag {
        0 => CornerShape::parse(s).map(|v| v.css()),
        1 => ShapeOutside::parse(s).map(|v| v.css()),
        _ => ClipPath::parse(s).map(|v| v.css()),
    }
}
fn batch(n: usize) -> u64 {
    let mut sum = 0;
    for _ in 0..n {
        for &input in INPUTS {
            let value = black_box(evaluate(black_box(input)));
            sum += value.as_ref().map_or(0, |s| s.len() as u64);
        }
    }
    sum
}

fn main() {
    for &input in INPUTS {
        println!("{:?}", evaluate(input));
    }
    if std::env::args().nth(1).is_none() {
        return;
    }
    let warmup = 500;
    let reps = 10000;
    black_box(batch(warmup));
    let start = Instant::now();
    let sum = batch(reps);
    println!(
        "{} {sum} {} {}",
        start.elapsed().as_nanos(),
        warmup * INPUTS.len(),
        reps * INPUTS.len()
    );
}

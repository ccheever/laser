include!("colors_reference.inc");
use std::{hint::black_box, time::Instant};
const INPUTS: [(u32, &str); 10] = [
    (0, "#1234"),
    (0, "hsl(60 50% 30%)"),
    (1, "#ffeeddcc"),
    (1, "#xyz"),
    (2, "lab(5 6 7)"),
    (2, "light-dark(#fff, color(display-p3 1 0 0))"),
    (2, "currentColor"),
    (3, "rgb(1.5 2 3)"),
    (4, "color(--Brand 0.5 / .75)"),
    (4, "color(--missing 1)"),
];
fn batch(n: usize) -> u64 {
    let mut sum = 0;
    for _ in 0..n {
        for (mode, text) in INPUTS {
            if let Some((v, css)) = black_box(parse(mode, black_box(text))) {
                sum ^= v[0];
                sum += css.len() as u64;
            }
        }
    }
    sum
}
fn main() {
    let _scope = scope();
    for (mode, text) in INPUTS {
        println!("{:?}", parse(mode, text));
    }
    black_box(batch(1000));
    let start = Instant::now();
    let answer = batch(10000);
    println!("{} {answer}", start.elapsed().as_nanos());
}

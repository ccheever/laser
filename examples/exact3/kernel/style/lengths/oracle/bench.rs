use exact_kernel_style::{style::theme::typeface, StyleId, StyleValue};
use std::{hint::black_box, time::Instant};

fn main() {
    use StyleId::*;
    let inputs = [
        (FontStyle, "italic 600 -exact-body/1.35 #12"),
        (FontFamily, "italic 600 -exact-body/1.35 #12"),
        (FontWeight, "16px/20px"),
        (LineHeight, "16px/20px"),
        (LineHeight, "300 italic 1EM/1.30  Georgia, serif "),
        (FontSize, "600 1rem \"Inter\", sans-serif"),
        (FontSize, "Inter"),
    ];
    for (id, s) in inputs {
        println!("{:?}", typeface::part(id, s));
    }
    let batch = |n| {
        let mut sum = 0u64;
        for _ in 0..n {
            for (id, s) in inputs {
                let v = typeface::part(black_box(id), black_box(s));
                let bits = match black_box(v) {
                    Some(StyleValue::Text(t)) => t.len() as u64,
                    Some(StyleValue::Number(x)) => x.to_bits(),
                    None => 0,
                    _ => unreachable!(),
                };
                sum = sum.wrapping_add(bits);
            }
        }
        sum
    };
    black_box(batch(1000));
    let now = Instant::now();
    let sum = batch(20000);
    println!("{} {sum}", now.elapsed().as_nanos());
}

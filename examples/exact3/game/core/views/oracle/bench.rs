include!(concat!(env!("TMPDIR"), "/pixel.rs"));
use std::hint::black_box;
use std::time::Instant;

#[allow(unused_imports)]
mod k {
    include!(env!("VIEWS_ABI"));
}

fn measure<const K: bool>(cases: &[(f32, f32)]) {
    let start = Instant::now();
    let mut total = 0u64;
    for _ in 0..25000 {
        for &(points, scale) in black_box(cases) {
            let pixels = if K {
                k::gc_views_pixels(points, scale).unwrap()
            } else {
                rust_pixels(points, scale)
            };
            total += u64::from(black_box(pixels));
        }
    }
    println!("{} {total}", start.elapsed().as_nanos());
}
fn main() {
    let cases: Vec<_> = include_str!("vectors")
        .lines()
        .filter_map(|line| {
            let mut cols = line.split_whitespace();
            if cols.next() != Some("pixels") {
                return None;
            }
            let mut read = || f32::from_bits(cols.next().unwrap().parse().unwrap());
            Some((read(), read()))
        })
        .collect();
    if std::env::args().nth(1).unwrap() == "rust" {
        measure::<false>(&cases)
    } else {
        measure::<true>(&cases)
    }
}

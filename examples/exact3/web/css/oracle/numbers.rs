fn samples() -> Vec<f64> {
    let mut xs = vec![/* css_sheet tests */, 0., -0., 0.1, 0.3, 1.25, -1.0, f32::MAX as f64,
                      f32::from_bits(1) as f64, f64::MAX, f64::from_bits(1), f64::INFINITY,
                      f64::NEG_INFINITY, f64::NAN, 1.0000000000000002];
    let mut seed = 0x87654321u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        xs.extend([f32::from_bits(seed) as f64, f64::from(seed) / 127.0]);
    }
    xs
}
#[cfg(not(bench))]
fn main() {
    for x in samples() {
        println!("{} {}", x.to_bits(), fmt_css_num(x));
    }
}

#[cfg(bench)]
include!("webcss.rs");

#[cfg(bench)]
fn main() {
    use std::{hint::black_box, time::Instant};
    let inputs = samples();
    let k = |x: f64| {
        let mut buf = vec![0; 350];
        let n = web_css_number(x.to_bits(), &mut buf).unwrap();
        buf.truncate(usize::try_from(n).unwrap());
        String::from_utf8(buf).unwrap()
    };
    for &x in &inputs {
        assert_eq!(k(x), fmt_css_num(x));
    }
    for pair in 0..9 {
        for which in [pair%2, 1-pair%2] {
            let start = Instant::now();
            let mut bytes = 0;
            for _ in 0..100 {
                for &x in &inputs {
                    let x = black_box(x);
                    let s = if which == 0 { fmt_css_num(x) } else { k(x) };
                    bytes += black_box(s).len();
                }
            }
            println!("{} {} {} {} {}", pair, ["rust","k"][which],
                     100*inputs.len(), bytes, start.elapsed().as_nanos());
        }
    }
}

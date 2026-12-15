use exact_core::{window2d::Window2D, CoreFault};
use std::io::{BufWriter, Write};

mod k {
    include!(env!("CORE_BINDINGS"));
}

fn draw(seed: &mut u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed
}

fn bounds() {
    let mut cases = vec![
        [10, 5, 11, 0, 0, 0, 0, 0],
        [10, 5, 1, 1, 0, 11, 0, 3],
        [10, 5, 1, 1, 5, 3, 0, 3],
        [10, 5, 1, 1, 0, 5, 0, 6],
        [10, 5, 0, 6, 0, 1, 0, 0],
        [0; 8],
        [u32::MAX, u32::MAX, 1, 1, u32::MAX - 1, u32::MAX, 0, 1],
        [100_000, 100, 1, 1, 10, 20, 5, 10],
    ];
    let mut seed = 0x103bd;
    for _ in 0..4096 {
        let mut sample = [0; 8];
        for v in &mut sample {
            *v = draw(&mut seed) % 17;
        }
        if seed & 1 == 0 {
            sample[0] = 15;
            sample[1] = 15;
        }
        cases.push(sample);
    }
    let mut file = BufWriter::new(std::fs::File::create("bounds.txt").unwrap());
    for &[r, c, s, t, a, b, x, y] in &cases {
        let expected = match Window2D::new(r, c, s, t).and_then(|mut w| w.scroll_step(a..b, x..y)) {
            Ok(_) => 0,
            Err(CoreFault::OutOfBounds) => 10,
            Err(e) => panic!("{e:?}"),
        };
        assert_eq!(k::core_window_bounds(r, c, s, t, a, b, x, y), Ok(expected));
        writeln!(file, "{r} {c} {s} {t} {a} {b} {x} {y} {expected}").unwrap();
    }
    println!("native bounds {}", cases.len());
}

mod window;
fn main() {
    bounds();
    window::check();
}

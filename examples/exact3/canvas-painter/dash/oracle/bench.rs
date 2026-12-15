#[path = "adapter/cursor.rs"]
mod cursor;
#[path = "adapter/dash.rs"]
mod dash;

use exact_canvas_painter::dashes::{Pattern, Stroke};
use exact_gpu_painter::{Allowance, Path, Transform};
use std::hint::black_box;

fn batch(d: &dyn Pattern, s: &Stroke, rounds: usize) -> u64 {
    let mut hash = 0u64;
    for _ in 0..rounds {
        let mut left = Allowance(4194304);
        let c = black_box(d).cut(black_box(s), &mut left).unwrap();
        hash = hash.wrapping_mul(31).wrapping_add(left.0 as u64);
        assert!(c.dots.is_empty());
        for r in c.runs {
            assert!(!r.closed);
            hash = hash.rotate_left(5) ^ r.points.len() as u64;
            for [x, y] in r.points {
                hash = hash.rotate_left(7) ^ ((x.to_bits() as u64) << 32) ^ y.to_bits() as u64;
            }
        }
    }
    black_box(hash)
}

fn main() {
    let mut p = Path::new();
    p.move_to(0., 3.).line_to(16384., 3.);
    let s = Stroke {
        path: &p,
        shift: [0.; 2],
        rectangle: false,
        caps: false,
        matrix: Transform::identity(),
        offset: -1.25,
    };
    let mut lengths = [3., 5.].into_iter();
    let pattern: std::sync::Arc<dyn Pattern> = if std::env::args().nth(1).unwrap() == "rust" {
        exact_canvas_painter_dash::DASHES
            .accept(&mut lengths)
            .unwrap()
            .unwrap()
    } else {
        std::sync::Arc::new(dash::Dash::new(lengths).unwrap())
    };
    let _ = batch(pattern.as_ref(), &s, 4);
    let t = std::time::Instant::now();
    let hash = batch(pattern.as_ref(), &s, 128);
    println!("{} {hash}", t.elapsed().as_nanos());
}

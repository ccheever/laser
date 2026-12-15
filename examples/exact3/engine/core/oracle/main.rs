use exact_core::{window2d::Window2D, CoreFault};
use std::io::{BufWriter, Write};

include!(env!("FIXTURES"));
#[cfg(debug_assertions)]
include!(env!("PRIVATE_PAGES"));
#[cfg(debug_assertions)]
#[allow(dead_code)]
mod journal;
#[cfg(debug_assertions)]
mod pages;
mod slots;
mod values;

fn draw(seed: &mut u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed
}

fn bounds() {
    let mut cases = DENIED.to_vec();
    cases.extend([
        [10, 5, 0, 6, 0, 1, 0, 0],
        [0; 8],
        [u32::MAX, u32::MAX, 1, 1, u32::MAX - 1, u32::MAX, 0, 1],
        [100_000, 100, 1, 1, 10, 20, 5, 10],
    ]);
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
        writeln!(file, "{r} {c} {s} {t} {a} {b} {x} {y} {expected}").unwrap();
    }
    println!("Rust bounds {}", cases.len());
}

include!(env!("PRIVATE_WINDOW"));
mod window;
fn main() {
    values::table();
    slots::session();
    #[cfg(debug_assertions)]
    pages::snapshot();
    if cfg!(debug_assertions) {
        return;
    }
    values::actions();
    slots::columns();
    bounds();
    window::check();
    private_window::exhaustion();
}

include!(env!("BINDINGS"));
use exact_canvas::list::*;
include!("grammar.rs");
use exact_canvas as subject;
include!("probe.rs");
fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        if mode == "probe" {
            print!("{}", audit_probe());
            return;
        }
        return bench(&mode);
    }
    let mut seed = 0x12345u32;
    let mut count = 0;
    for i in 0..4096 {
        let mut w = Writer::new();
        w.op(Op::MoveTo, &[1., 2.]);
        w.op(Op::Font, &[10., 400., 0., 100., 0., 0., 0., 0., 0., 115.]);
        if i % 3 != 0 {
            w.op(
                if i % 3 == 1 {
                    Op::StrokeText
                } else {
                    Op::FillText
                },
                &[0., 10., 1., 0., 65.],
            );
        }
        let mut bytes = w.finish();
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let j = seed as usize % bytes.len();
        if i % 2 == 1 {
            bytes[j] ^= (seed >> 16) as u8;
        }
        if i % 5 == 0 {
            bytes.truncate(j);
        }
        assert_eq!(ffi::canvas_draws_text(&bytes).unwrap(), draws_text(&bytes));
        count += 1;
    }
    println!("{count} text scans");
    grammar();
}
fn workload() -> Vec<u8> {
    let mut w = Writer::new();
    for i in 0..64 {
        w.op(Op::LineTo, &[i as f64, 0.5]);
    }
    w.op(Op::StrokeText, &[0., 10., 1., 0., 65.]);
    w.finish()
}
fn reference(b: &[u8]) -> bool {
    draws_text(b)
}
fn candidate(b: &[u8]) -> bool {
    ffi::canvas_draws_text(b).unwrap()
}
fn bench(mode: &str) {
    use std::{hint::black_box, time::Instant};
    let bytes = workload();
    let start = Instant::now();
    let mut ok = 0;
    for _ in 0..100000 {
        ok += if mode == "rust" {
            reference(black_box(&bytes))
        } else {
            candidate(black_box(&bytes))
        } as usize;
    }
    assert_eq!(ok, 100000);
    println!("{mode} 100000 calls {} ns", start.elapsed().as_nanos());
}

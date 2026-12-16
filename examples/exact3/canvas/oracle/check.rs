include!(env!("BINDINGS"));
use exact_canvas::list::*;
include!("grammar.rs");
use exact_canvas as subject;
include!("probe.rs");
include!("regressions.rs");
include!("cache.rs");
fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        if mode == "probe" {
            print!("{}", audit_probe());
            return;
        }
        if mode == "contracts" {
            for group in 0..7 {
                println!("{}", observations(group));
            }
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
    pen_cases();
    cache_cases();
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

// Compare the published operands as well as the state. Repeating the
// previous value must leave even the sign bit of a zero unchanged.
fn pen_cases() {
    let ctx = Context2d::new();
    let mut p = ffi::canvas_pen_default().unwrap();
    let mut seed = 0x57d0021bceab2341u64;
    let mut dst = [0.; 2];
    let mut w = Writer::new();
    let edge = [
        0.,
        -0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        1.,
        1.,
        -1.,
        2.,
        0.5,
        0.,
        -0.,
    ];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let v = edge
            .get(i % 64)
            .copied()
            .unwrap_or_else(|| f64::from_bits(seed));
        macro_rules! assign {
            ($set:ident,$get:ident,$field:ident,$op:ident,$second:expr) => {{
                ctx.$set(v);
                let cmd =
                    ffi::canvas_pen_set(&mut p, Op::$op as u32, $second, v, b"", &mut dst).unwrap();
                if cmd != 0 {
                    w.op(
                        Op::from_code(cmd & 65535).unwrap(),
                        &dst[..(cmd >> 16) as usize],
                    );
                }
                assert_eq!(ctx.$get().to_bits(), p.$field.to_bits());
            }};
        }
        assign!(set_line_width, line_width, width, LineWidth, false);
        assign!(set_miter_limit, miter_limit, miter, MiterLimit, false);
        assign!(
            set_line_dash_offset,
            line_dash_offset,
            dash_offset,
            LineDashOffset,
            false
        );
        assign!(set_global_alpha, global_alpha, alpha, GlobalAlpha, false);
        assign!(set_shadow_blur, shadow_blur, blur, ShadowBlur, false);
        assign!(set_shadow_offset_x, shadow_offset_x, x, ShadowOffset, false);
        assign!(set_shadow_offset_y, shadow_offset_y, y, ShadowOffset, true);
        let list = [0., v, 1.];
        let a = &list[..i % 4];
        ctx.set_line_dash(a).unwrap();
        let mut d = [0.; 6];
        let n = ffi::canvas_pen_dash(a, &mut d).unwrap();
        if n != 0 {
            let b = &d[..(n - 1) as usize];
            w.op(Op::LineDash, b);
            assert!(ctx
                .get_line_dash()
                .iter()
                .map(|x| x.to_bits())
                .eq(b.iter().map(|x| x.to_bits())));
        }
        if i % 128 == 127 || i == 999999 {
            assert_eq!(ctx.take_lists(), vec![w.finish()]);
            w = Writer::new();
        }
    }
    println!("1000000 generated inputs each for seven pen setters and dash");
}

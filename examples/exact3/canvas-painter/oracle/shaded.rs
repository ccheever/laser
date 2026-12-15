// Successful submissions matter here. Missing images would turn every
// draw into a refusal before path construction or texture sampling.
use exact_canvas::list::{Op, Writer};
use exact_canvas_painter::{self as stock, CanvasError, Image};
use exact_gpu_painter::*;
use k_painter as port;
include!("trace.rs");

fn next(s: &mut u64) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    (*s >> 32) as u32
}

fn scene(kind: usize, seed: &mut u64) -> Vec<u8> {
    use Op::*;
    let mut w = Writer::new();
    let x = (next(seed) % 128) as f64 / 8. - 4.;
    let y = (next(seed) % 128) as f64 / 8. - 4.;
    let choice = next(seed);
    let tiny = [
        f64::from_bits(1),
        -1e-46,
        1e-46,
        1e-30,
        0.,
        -0.,
        1e-308,
        1e-45,
    ];
    let t = tiny[(choice as usize >> 8) % tiny.len()];
    let color = f64::from(next(seed) % 256);
    if kind <= 1 {
        w.op(Image, &[7., 115.]);
        w.op(
            ImageSmoothing,
            &[(choice & 1) as f64, if choice % 17 == 0 { 2. } else { 0. }],
        );
        if kind == 0 {
            let mut a = [7., 0., 0., 2., 2., x, y, 4., 4.];
            match next(seed) % 14 {
                0 => a[7] = t,
                1 => a[8] = t,
                2 => a[3] = 1e60,
                3 => a[4] = 1e60,
                4 => {
                    a[7] = t;
                    a[8] = t;
                }
                5 => a[7] = -4.,
                6 => a[8] = -4.,
                7 => a[1] = x,
                8 => a[2] = y,
                9 => a[3] = t,
                10 => a[4] = t,
                11 => a[7] = 1e60,
                12 => {
                    a[1] = 1.;
                    a[3] = -2.;
                }
                _ => {}
            }
            w.op(DrawImage, &a);
            return w.finish();
        }
        w.op(Pattern, &[1., 7., (next(seed) % 4) as f64]);
        let (scale, shear) = match next(seed) % 5 {
            0 => (1e-308, 0.),
            1 => (-1e-308, 0.),
            2 => (t, 0.),
            _ => (1., y / 16.),
        };
        w.op(PatternTransform, &[1., scale, shear, 0.25, 1., x, y]);
        w.op(FillPattern, &[1.]);
    } else {
        match kind {
            2 => w.op(
                LinearGradient,
                &[1., x, y, if choice % 4 == 0 { 1e25 } else { y }, x + 1.],
            ),
            3 => {
                let r = [0., 1., 2., -1., 1e150, 1e-200][choice as usize % 6];
                w.op(
                    RadialGradient,
                    &[1., x, y, r, y, x, (next(seed) % 10) as f64],
                );
            }
            _ => {
                let angle = [t, x, y, 0., 1e308, -2.4310414e21][choice as usize % 6];
                w.op(ConicGradient, &[1., angle, x, y]);
            }
        }
        w.op(ColorStop, &[1., 0., color, 255., 0., 1.]);
        w.op(ColorStop, &[1., 1., 255., color, 255., 0.5]);
        w.op(FillGradient, &[1.]);
    }
    w.op(FillRect, &[0., 0., 8., 8.]);
    w.finish()
}

fn bits(v: f32) -> u32 {
    if v.is_nan() {
        f32::NAN.to_bits()
    } else {
        v.to_bits()
    }
}

fn main() {
    let mut seed = 0x9e3779b97f4a7c15;
    let mut counts = [[0u64; 4]; 5];
    for i in 0..1_100_000 {
        let kind = i % counts.len();
        let bytes = scene(kind, &mut seed);
        macro_rules! translate {
            ($p:ident) => {{
                let mut c = $p::Context::new([8, 8]).unwrap();
                if kind <= 1 {
                    c.add_image(
                        "s",
                        $p::Image {
                            width: 2,
                            height: 2,
                            pixels: vec![
                                [9, 8, 7, 255],
                                [0, 255, 0, 255],
                                [0, 0, 255, 255],
                                [0, 0, 0, 0],
                            ],
                        },
                    )
                    .unwrap();
                }
                c.translate(&[&bytes]).map_err(|e| format!("{e:?} {e}"))
            }};
        }
        let a = translate!(stock);
        let b = translate!(port);
        let row = &mut counts[kind];
        row[0] += 1;
        assert_eq!(
            a.as_ref().err(),
            b.as_ref().err(),
            "error at {i} {bytes:02x?}"
        );
        let Ok(a) = a else {
            row[1] += 1;
            continue;
        };
        let b = b.unwrap();
        assert_eq!(a.0.len(), b.0.len(), "commands at {i} {bytes:02x?}");
        assert_eq!(
            cp_trace::signature(&a),
            cp_trace::signature(&b),
            "signature at {i} {bytes:02x?}"
        );
        for (l, r) in a.0.iter().zip(&b.0) {
            if let PainterCommand::Draw {
                ink: Ink::Shaded(left),
                path: p,
                ..
            } = l
            {
                let PainterCommand::Draw {
                    ink: Ink::Shaded(right),
                    path: q,
                    ..
                } = r
                else {
                    panic!("missing shade at {i} {bytes:02x?}")
                };
                row[2] += 1;
                assert_eq!(p.verbs().len(), q.verbs().len(), "path at {i} {bytes:02x?}");
                if i % 32 == 0 {
                    for y in 0..8 {
                        for x in 0..8 {
                            assert_eq!(
                                left.sample(x, y).map(bits),
                                right.sample(x, y).map(bits),
                                "pixel {x} {y} at {i} {bytes:02x?}"
                            );
                            row[3] += 1;
                        }
                    }
                }
            }
        }
    }
    for (name, [total, refused, painted, samples]) in
        ["drawImage", "pattern", "linear", "radial", "conic"]
            .into_iter()
            .zip(counts)
    {
        assert!(painted > 0 && samples > 0);
        println!("{name} {total} {refused} {painted} {samples}");
    }
}

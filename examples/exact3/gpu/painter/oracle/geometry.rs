#[path = "positions.rs"]
mod positions;
#[path = "builders.rs"]
mod builders;
#[path = "tiles.rs"]
mod tiles;
use super::pack;
use exact_gpu_painter::*;
use std::fmt::Write;

fn vector(mode: u32, input: &[u32], credit: u64, left: u64, output: Option<Vec<u32>>) {
    let mut serialized = String::new();
    for x in input {
        write!(serialized, "{x:08x}").unwrap();
    }
    let mut answer = String::new();
    if let Some(words) = output {
        for x in words {
            write!(answer, "{x:08x}").unwrap();
        }
    } else {
        answer.push('-')
    }
    println!("{mode} {credit} {left} {serialized} {answer}");
}

fn flatten(path: &Path, t: Transform, device: bool, credit: usize) {
    let mut left = Allowance(credit);
    let result = if device {
        path.flatten_within(t, &mut left)
    } else {
        path.user_contours_within(t, &mut left)
    };
    vector(
        device as u32,
        &pack::path_words(path, t),
        credit as u64,
        left.0 as u64,
        result.ok().map(|cs| pack::contour_words(&cs)),
    );
}

// Intercept calls from the coverage fixture in this harness only.
fn rasterize(p: &Path, rule: FillRule, t: Transform, w: u32, h: u32) -> SparseStripMask {
    flatten(p, t, true, usize::MAX);
    let m = exact_gpu_painter::rasterize(p, rule, t, w, h);
    let mut src = vec![rule as u32, w, h];
    src.extend(pack::contour_words(&p.flatten(t)));
    vector(3, &src, 0, 0, Some(pack::mask_words(&m)));
    m
}

include!(concat!(env!("S"), "/coverage.rs"));

#[allow(dead_code)]
mod rounding {
    include!(concat!(env!("R"), "/src/raster.rs"));
    pub(super) fn cases() {
        for (u, v, s) in [(0x3ce838f8, 0x3feafa5a, 0x3edd93a5),
                          (0x3d3e5e36, 0x3efe1753, 0x3f5c2575)] {
            let r = ramp(f32::from_bits(u), f32::from_bits(v), 0);
            let p = f32::from_bits(s) * (1. - r);
            super::vector(18, &[u, v, s], 0, 0, Some(vec![r.to_bits(),p.to_bits()]));
        }
    }
}

pub fn harvest() {
    fixtures();
    tiles::cases();
    stack_cases();
    builders::cases();
    builders::arcs();
    positions::cases();
    rounding::cases();
    let id = Transform::identity();
    let far = 2f32.powi(80);
    for ps in [
        [[0., 0.], [2097152., 1048576.], [0., 32.]],
        [[-far, -far], [far, far], [-far, far]],
    ] {
        for n in 0..=5 {
            flatten(&area::polygon(&ps), id, true, n);
        }
    }
    let mut p = Path::new();
    p.move_to(0., 0.).cubic_to(1e4, 0., -1e4, 1e4, 1e4, 1e4);
    let n = p.flatten(id)[0].points.len();
    for limit in [n - 1, n] {
        flatten(&p, id, false, limit);
    }
    let mut seed = 0x9e3779b9u32;
    for _ in 0..12 {
        let mut f = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as i32 % 256) as f32 / 16.
        };
        let mut p = Path::new();
        p.line_to(f(), f())
            .quad_to(f(), f(), f(), f())
            .close()
            .line_to(f(), f());
        flatten(&p, Transform::translate(f(), f()), true, 512);
    }
    flatten(&p, Transform::scale(f32::NAN, 1.), true, 1);
    let cs = vec![Contour {
        points: vec![[-1., 0.], [0., 0.], [1., 2.]],
        closed: false,
    }];
    let style = StrokeStyle { width: f32::from_bits(0x40b8b334), ..Default::default() };
    let mut left = Allowance(99);
    let result = stroke_within(cs.clone(), style, id, &mut left).unwrap();
    vector(2, &pack::stroke_words(&cs, style, id), 99, left.0 as u64,
           Some(pack::contour_words(&result)));
    for cap in [LineCap::Butt, LineCap::Round, LineCap::Square] {
        for join in [LineJoin::Miter, LineJoin::Round, LineJoin::Bevel] {
            for closed in [true, false] {
                let t = Transform::translate(1., 2.).multiply(Transform::scale(2., 0.75));
                let style = StrokeStyle {
                    width: 3.25,
                    cap,
                    join,
                    miter_limit: 1.75,
                };
                let cs = vec![Contour {
                    points: vec![[1., 0.], [1., 0.], [6., 2.], [7., 5.], [6., 2.], [1., 0.]],
                    closed,
                }];
                for credit in [3, 10, 1024] {
                    let mut left = Allowance(credit);
                    let result = stroke_within(cs.clone(), style, t, &mut left);
                    vector(
                        2,
                        &pack::stroke_words(&cs, style, t),
                        credit as u64,
                        left.0 as u64,
                        result.ok().map(|cs| pack::contour_words(&cs)),
                    );
                }
            }
        }
    }
    for x in [2.5, 2., -2., 9., 0.125] {
        let path = Path::rect(x, 0., 6., 9.);
        let mut stack = ClipStack::new(9, 9);
        let shape =
            exact_gpu_painter::rasterize(&Path::rect(0., 2.5, 9., 4.), FillRule::NonZero, id, 9, 9);
        stack.clip(&path, FillRule::NonZero, id);
        let mut first = pack::mask_words(&shape);
        let (mode, other) = match &stack.current {
            ClipState::ScissorRect(r) => (1, vec![r.x, r.y, r.width, r.height]),
            ClipState::Mask(m) => (2, pack::mask_words(m)),
            _ => unreachable!(),
        };
        first.insert(0, 1 + first.len() as u32);
        first.extend(other);
        vector(
            mode + 3,
            &first,
            0,
            0,
            Some(pack::mask_words(&stack.apply(shape))),
        );
    }
    for (n, sigma) in [
        (64, 2.),
        (512, 16.),
        (8, -1.),
        (8, 1e30),
        (8, 5000.),
        (8, f32::INFINITY),
        (8, f32::NAN),
        (8, f32::MAX),
        (8, 0.),
        (8, 0.5),
        (8, 0.75),
        (8, 1.5),
        (8, 2.),
        (8, 3.5),
        (8, 3.),
        (8, 7.),
    ] {
        let side = n as f32 / 4.;
        let path = Path::rect(side, side, side, side);
        let mut words = vec![n, sigma.to_bits()];
        words.extend(pack::path_words(&path, id));
        let value = blur_samples(&path, sigma, n, n);
        let cost=value.unwrap_or(u64::MAX);
        vector(6, &words, cost, cost, value.map(|_| vec![]));
        if n == 8 && cost <= BLUR_SAMPLES {
            let m = crate::private_blur::blur(&path, FillRule::NonZero, sigma, n, n);
            let mut answer = vec![0; 10];
            for s in &m.spans {
                answer.extend([s.x, s.y, s.width, s.bytes.len() as u32]);
                answer.extend(s.bytes.iter().copied().map(u32::from));
            }
            vector(7, &words, 0, 0, Some(answer));
        }
    }
}

fn stack_cases() {
    let mut stack = ClipStack::new(12, 9);
    let mut states = Vec::new();
    let mut answers = Vec::new();
    for (x, y, w, h) in [
        (0., 0., 10., 9.),
        (1., 2., 11., 6.),
        (0.5, 0.25, 8., 6.),
        (3., 3., 5., 4.),
        (2.25, 2.25, 4., 5.),
        (20., 40., 1., 1.),
    ] {
        let current = pack::state_words(&stack.current);
        stack.save();
        states.push(current.len() as u32);
        states.extend(&current);
        let mut src = vec![current.len() as u32];
        src.extend(current);
        let path = Path::rect(x, y, w, h);
        let t = Transform::identity();
        src.extend(pack::path_words(&path, t));
        stack.clip(&path, FillRule::NonZero, t);
        vector(11, &src, 0, 0, Some(pack::state_words(&stack.current)));
    }
    for _ in 0..6 {
        stack.restore();
        let v = pack::state_words(&stack.current);
        answers.push(v.len() as u32);
        answers.extend(v);
    }
    vector(12, &states, 0, 0, Some(answers));
}

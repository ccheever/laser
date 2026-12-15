// Compiled alongside the pin's private modules in the scratch test harness.
// Compare all public cuts again against the separately linked stock crate.
use crate::cursor::Meter;
use exact_canvas_painter::dashes::{Refusal, Stroke};
use exact_gpu_painter::{Allowance, Contour, PathVerb, Point, Transform};
use std::io::Write;

pub fn encode(v: &[PathVerb], t: Transform) -> Vec<u32> {
    let mut data = t.0.map(f32::to_bits).to_vec();
    for verb in v {
        let start = data.len();
        let mut add = |tag: u32, p: &[Point]| {
            data.push(tag);
            data.extend(p.iter().flatten().map(|x| x.to_bits()));
        };
        match *verb {
            PathVerb::Move(a) => add(0, &[a]),
            PathVerb::Line(a) => add(1, &[a]),
            PathVerb::Quad(a, b) => add(2, &[a, b]),
            PathVerb::Cubic(a, b, c) => add(3, &[a, b, c]),
            PathVerb::QuarterArc(a, b, c) => add(4, &[a, b, c]),
            PathVerb::Close => add(5, &[]),
        }
        data.resize(start + 7, 0);
    }
    data
}

fn coordinate(x: f32) -> u32 {
    if x.is_nan() {
        f32::NAN.to_bits()
    } else {
        x.to_bits()
    }
}

pub fn answer(r: Result<(&[Contour], &[Point]), &Refusal>) -> (u32, Vec<u32>) {
    let (runs, dots) = match r {
        Ok(v) => v,
        Err(Refusal::Exhausted) => return (1, vec![]),
        Err(Refusal::Transitions) => return (2, vec![]),
    };
    let mut words = vec![0];
    for run in runs {
        assert!(!run.closed);
        words.push(u32::try_from(run.points.len()).unwrap());
        words.extend(run.points.iter().flatten().copied().map(coordinate));
    }
    words[0] = u32::try_from(words.len()).unwrap();
    for p in dots {
        words.push(1);
        words.extend(p.map(coordinate));
    }
    (0, words)
}
pub fn stock(input: &[f64], s: &Stroke, left: usize) -> (usize, (u32, Vec<u32>)) {
    let d = exact_canvas_painter_dash::DASHES
        .accept(&mut input.iter().copied())
        .unwrap()
        .unwrap();
    let mut a = Allowance(left);
    let r = d.cut(s, &mut a);
    (a.0, answer(r.as_ref().map(|c| (&c.runs[..], &c.dots[..]))))
}

pub fn save(
    op: u32,
    input: &[f64],
    src: Vec<u32>,
    caps: bool,
    rect: bool,
    params: [f64; 3],
    left: usize,
    m: &Meter,
    (status, dst): (u32, Vec<u32>),
) {
    let mut data = vec![];
    for w in [
        op,
        caps as u32 + 2 * rect as u32,
        u32::try_from(input.len()).unwrap(),
        u32::try_from(src.len()).unwrap(),
        u32::try_from(dst.len()).unwrap(),
        status,
    ] {
        data.extend(w.to_le_bytes());
    }
    for w in params
        .map(f64::to_bits)
        .into_iter()
        .chain([
            m.left.0 as u64,
            m.work,
            m.visits,
            (crate::cursor::CUT_LIMIT - m.transitions()) as u64,
            left as u64,
        ])
        .chain(input.iter().map(|f| f.to_bits()))
    {
        data.extend(w.to_le_bytes());
    }
    for w in src.into_iter().chain(dst) {
        data.extend(w.to_le_bytes());
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("vectors.bin")
        .unwrap();
    file.write_all(&(u32::try_from(data.len()).unwrap()).to_le_bytes())
        .unwrap();
    file.write_all(&data).unwrap();
    writeln!(
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("names")
            .unwrap(),
        "{}",
        std::thread::current().name().unwrap()
    )
    .unwrap();
}

#[test]
fn boundaries() {
    use exact_gpu_painter::Path;
    let mut p = Path::new();
    p.close()
        .line_to(3., 4.)
        .line_to(9., 12.)
        .close()
        .line_to(13., 6.);
    let mut curve = Path::new();
    curve
        .move_to(1., 2.)
        .quad_to(3., 6., 7., 1.)
        .cubic_to(6., 0., 5., 4., 2., 3.);
    let mut lost = Path::new();
    lost.move_to(0., 0.)
        .line_to(1e20, 0.)
        .line_to(1e20, 1.)
        .line_to(0., 3.);
    let mut overflow = Path::new();
    overflow.move_to(-3e38, 0.).line_to(3e38, 0.);
    let mut bent = Path::new();
    bent.move_to(1., 1.)
        .quad_to(5., 6., 2., 2.)
        .line_to(8., 3.)
        .close();
    let arc = Path::round_rect(0., 0., 12., 16., [2.; 4]);
    let rect = Path::rect(0., 0., 10., 6.);
    let mut tiny = Path::new();
    tiny.move_to(0., 0.).line_to(1e-6, 0.);
    let empty = Path::new();
    let call = |path: &Path, pattern: &[f64], left, offset, matrix, rectangle, caps| {
        let s = Stroke {
            path,
            shift: [0.5, -1.25],
            rectangle,
            caps,
            matrix,
            offset,
        };
        let d = crate::dash::Dash::new(pattern.iter().copied()).unwrap();
        let _ = crate::dash::observe_cut(&d, &s, left);
    };
    let id = Transform::identity();
    // A closing leg absorbed by the accumulated length leaves unequal
    // endpoints. Inserting the start of the held dash changes the join.
    let mut absorbed = Path::new();
    absorbed
        .move_to(1., 1.)
        .line_to(1e9, 1.)
        .line_to(0., 0.)
        .close();
    call(&absorbed, &[1e8, 1e8, 2e9, 1e9], 100, 0., id, false, false);
    let mut wide = Path::new();
    wide.move_to(0., 0.).line_to(3e20, 4e20);
    call(&wide, &[4e20, 2e20], 100, 0., id, false, false);
    call(&bent, &[200., 1.], 4000, 0., id, true, true);
    call(&rect, &[4., 2.], 100, 6., id, true, false);
    call(&rect, &[4., 2.], 100, -6., id, true, false);
    for path in [
        &p, &curve, &lost, &overflow, &bent, &arc, &rect, &tiny, &empty,
    ] {
        for offset in [-9.0, 0., 1.5, 4., 1e80, -1e-30] {
            call(path, &[2., 1., 0., 1.], 4000, offset, id, true, true);
        }
    }
    for path in [&p, &curve, &rect] {
        for left in 0..110 {
            call(path, &[5., 4.], left, -1., id, true, false);
        }
    }
    for t in [
        Transform::scale(0., 0.),
        Transform::scale(2., 0.5),
        Transform::scale(f32::INFINITY, 1.),
    ] {
        call(&curve, &[6., 2.], 4000, 0., t, false, true);
    }
    // A count exactly at the coarse guard and one just beyond it.
    for len in [262148., 262149.] {
        let mut line = Path::new();
        line.move_to(0., 0.).line_to(len, 0.);
        call(&line, &[1., 1.], 14, 0., id, false, false);
    }
    let mut seed = 0x5ea7u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 24) as f32 / 8. - 16.
    };
    for i in 0..64 {
        let mut path = Path::new();
        path.move_to(next(), next())
            .line_to(next(), next())
            .quad_to(next(), next(), next(), next())
            .cubic_to(next(), next(), next(), next(), next(), next());
        if i % 2 == 0 {
            path.close();
        }
        call(
            &path,
            &[f64::from(next().abs()), f64::from(next().abs()) + 0.125],
            5000,
            f64::from(next()),
            Transform::scale(1.25, 2.),
            false,
            i % 3 == 0,
        );
    }
}

// Compare both refusal reasons at the last paid path arrival. The same
// lengths and credits are used in test_dash_limit_priority.
#[test]
fn refusal_priority() {
    use exact_gpu_painter::Path;
    let mut cases = 0;
    for (length, left, expected) in [(262149., 12, 1), (262149., 13, 2), (262148., 13, 1)] {
        let mut path = Path::new();
        path.move_to(0., 0.).line_to(length, 0.);
        let stroke = Stroke {
            path: &path,
            shift: [0.; 2],
            rectangle: false,
            caps: false,
            matrix: Transform::identity(),
            offset: 0.,
        };
        let (remaining, (status, words)) = stock(&[1., 1.], &stroke, left);
        assert_eq!((remaining, status, words.len()), (0, expected, 0));
        cases += 1;
    }
    std::fs::write("precedence", cases.to_string()).unwrap();
}

// Repeatedly adding 1.5 rounds the period up to 16_777_226.
// Probe the last ordinary interval, fallthrough and exact period.
pub fn rounding() {
    use exact_gpu_painter::Path;
    let input = [16_777_216., 1.5, 1.5, 1.5, 1.5, 1.5];
    let d = crate::dash::Dash::new(input.into_iter()).unwrap();
    let mut line = Path::new();
    line.move_to(0., 0.).line_to(10., 0.);
    for value in [16_777_222., 16_777_224., 16_777_226.] {
        let side = value / 4.;
        let rect = Path::rect(0., 0., side, side);
        for (path, rectangle, offset, left) in [
            (&line, false, f64::from(value), 1000),
            (&rect, true, 0., 10000),
        ] {
            let stroke = Stroke {
                path,
                shift: [0.; 2],
                rectangle,
                caps: true,
                matrix: Transform::identity(),
                offset,
            };
            crate::dash::observe_cut(&d, &stroke, left).unwrap();
        }
    }
}

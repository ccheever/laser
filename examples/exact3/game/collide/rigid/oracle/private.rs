use exact_game_rigid_source::{Fault, Faults, Part};
trait Has {
    fn has(self, f: Fault) -> bool;
}
impl Has for Faults {
    fn has(self, f: Fault) -> bool {
        self == Faults::of(&[f])
    }
}
fn f(v: f32) -> u64 {
    v.to_bits().into()
}
fn vector(op: u64, a: &[u64], b: &[u64]) {
    let words = std::iter::once(op)
        .chain([a.len() as u64, b.len() as u64])
        .chain(a.iter().chain(b).copied());
    println!(
        "{}",
        words.map(|n| n.to_string()).collect::<Vec<_>>().join(" ")
    );
}
fn private() {
    use exact::Dyadic as D;
    let vals = [
        -f32::MAX,
        -3.,
        -1e-45,
        0.,
        1e-45,
        0.75,
        1.,
        1.000_000_1,
        f32::MAX,
        -0.375,
        f32::MIN_POSITIVE,
        16777215.,
        16777216.,
        -1.,
        3.,
        6.,
        1e30,
        1e-30,
    ];
    for a in vals {
        let d = D::of(a);
        vector(1, &[0, f(a), 0], &[f(d.narrow().unwrap())]);
        for b in vals {
            let e = D::of(b);
            for (i, x) in [d.minus(e), d.times(e), d.over(e)].into_iter().enumerate() {
                vector(
                    1,
                    &[i as u64 + 1, f(a), f(b)],
                    &[x.and_then(|v| v.narrow()).map(f).unwrap_or(u64::MAX)],
                );
            }
            vector(1, &[4, f(a), f(b)], &[(d.order(e) as i32 + 1) as u64]);
        }
    }
    let unit = [0., 1.];
    for [a, b, c, d] in [
        [[0., 1e20], unit, [-1., 1e20], unit],
        [[-1., 1e20], unit, [0., 1e20], unit],
        [[0., 3.], [1., 2.], unit, [2., 5.]],
        [[0., -3.], [1., 2.], unit, [2., 5.]],
        [[1e30, 1e-30], unit, unit, unit],
    ] {
        vector(
            2,
            &[a, b, c, d].concat().into_iter().map(f).collect::<Vec<_>>(),
            &[exact::less(a, b, c, d).map(u64::from).unwrap_or(2)],
        );
    }
    for x in -8..8 {
        for y in -8..8 {
            for v in 0..4 {
                vector(
                    3,
                    &[Part::cell([x, y]).bits(), v.into()],
                    &[tally::mark([x, y], v)],
                );
            }
        }
    }
    for x in [
        -1e40,
        -1e-44,
        -0.0,
        0.,
        1e-50,
        0.1,
        -0.1,
        3.5,
        f32::MAX as f64,
        1e40,
        f64::INFINITY,
    ] {
        vector(
            4,
            &[x.to_bits()],
            &[
                round::nearest(x, Faults::NONE).map(f).unwrap_or(u64::MAX),
                f(round::above(x)),
                f(round::below(x)),
            ],
        );
    }
    let facet = |p: Part, i: u8, o: [f32; 3], x: patch::Slope, z: patch::Slope| {
        let a = patch::Patch::facet(p, i, o, x, z).words();
        let mut args = vec![p.bits(), i.into()];
        args.extend(
            o.into_iter()
                .chain(x.into_iter().flatten())
                .chain(z.into_iter().flatten())
                .map(f),
        );
        vector(5, &args, &a);
    };
    for (i, j, k) in [
        (0, 0, 0),
        (0, 0, 1),
        (7, -3, 0),
        (-40, 9, 1),
        (4096, -4096, 0),
    ] {
        let x = 3. + i as f32 * 0.5;
        let z = j as f32 * 0.5 - 7.;
        let y = 0.25 * x - 1.5 * z + 3.;
        let (a, b, c, d) = (y, y + 0.125, y - 0.625, y - 0.75);
        facet(
            Part::cell([i, j]),
            k,
            [x, y, z],
            [if k == 0 { [d, c] } else { [a, b] }, [x, x + 0.5]],
            [if k == 0 { [a, d] } else { [b, c] }, [z, z + 0.5]],
        );
    }
    facet(
        Part::cell([3, 4]),
        1,
        [0.; 3],
        [unit, [0., 3.]],
        [[0.; 2], unit],
    );
    facet(
        Part::cell([3, 4]),
        0,
        [16777216., 0.5, 0.],
        [unit, unit],
        [[0.; 2], unit],
    );
}

fn full_width() {
    use exact::Dyadic as D;
    // Exercise the Rust order routine outside the binary32 exponent range.
    for (a, b) in [
        (1_500_000_000, -1_500_000_000),
        (i32::MAX, 0),
        (i32::MIN, i32::MAX),
        (i32::MAX, i32::MAX - 1),
        (i32::MIN, i32::MIN + 1),
    ] {
        for sign in [1, -1] {
            let x = exact::make(sign, a);
            for y in [exact::make(sign, b), exact::make(sign * 3, b)] {
                let mut data = vec![4];
                data.extend(exact::words(x));
                data.extend(exact::words(y));
                vector(17, &data, &[(x.order(y) as i32 + 1) as u64]);
            }
        }
    }
    let one = D::of(1.);
    let wide = D::of(2f32.powi(90)).minus(one).unwrap();
    let vals = [
        D::of(0.),
        one,
        D::of(-3.),
        D::of(0.125),
        D::of(2f32.powi(90)),
        wide,
        D::of(-2f32.powi(126)),
    ];
    for x in vals {
        for y in vals {
            for (n, d) in [x.minus(y), x.times(y), x.over(y)].into_iter().enumerate() {
                let mut a = vec![1 + n as u64];
                a.extend(exact::words(x));
                a.extend(exact::words(y));
                vector(
                    17,
                    &a,
                    &d.map(exact::words).map(Vec::from).unwrap_or_default(),
                );
            }
            let mut a = vec![4];
            a.extend(exact::words(x));
            a.extend(exact::words(y));
            vector(17, &a, &[(x.order(y) as i32 + 1) as u64]);
        }
    }
    for face in 0..6 {
        for line in [i64::MIN, -1, 0, 1, i64::MAX] {
            vector(
                18,
                &[face, line as u64],
                &patch::Patch::tile(face as u8, line).words(),
            );
        }
    }
    let wide = [[-1., 16777216.], [0., 1.]];
    let level = [[0., 0.], [0., 1.]];
    for (dx, dz) in [(wide, level), (level, wide)] {
        let p = Part::cell([7, -12]);
        let mut a = vec![p.bits(), 1, 0, 0, 0];
        a.extend(dx.into_iter().chain(dz).flatten().map(f));
        vector(5, &a, &patch::Patch::facet(p, 1, [0.; 3], dx, dz).words());
    }
    for (x, z) in [(0., 16777216.), (16777216., 0.)] {
        let p = Part::cell([-9, 4]);
        let slope = [[0., 1.], [0., 1.]];
        let y = 0.5;
        let words = patch::Patch::facet(p, 0, [x, y, z], slope, slope).words();
        vector(
            5,
            &[
                p.bits(),
                0,
                f(x),
                f(y),
                f(z),
                0,
                f(1.),
                0,
                f(1.),
                0,
                f(1.),
                0,
                f(1.),
            ],
            &words,
        );
    }
}

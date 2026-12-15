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

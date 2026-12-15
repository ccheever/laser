// Observe the gradient numerics before the next operation can mask them.
// The reference includes exactly the same libm substitutions as the API run.
include!(concat!(
    env!("S"),
    "/reference/canvas-painter/src/gradient.rs"
));
#[allow(dead_code)]
mod float_inputs;
use float_inputs::{EDGES, next, value};

#[link(name = "engine", kind = "static")]
unsafe extern "C" {}
#[allow(dead_code)]
mod k {
    include!(concat!(env!("S"), "/abi/engine.rs"));
}

fn bits(x: f32) -> u32 {
    if x.is_nan() {
        f32::NAN.to_bits()
    } else {
        x.to_bits()
    }
}
fn pack(a: f32, b: f32) -> u64 {
    a.to_bits() as u64 | ((b.to_bits() as u64) << 32)
}

fn main() {
    let seed = 0x8aedda369ee451d1;
    let mut s = seed;
    let narrow = [
        -0.,
        0.,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        f32::from_bits(1),
        f32::MAX,
        -f32::from_bits(1),
        f32::MIN,
    ];
    let mut totals = [0; 3];
    let mut none = 0;
    let mut colors = 0;
    let mut samples = 0;
    let mut angles = 0;
    let mut masks = [[0u16; 20]; 3];
    for i in 0..1_000_000 {
        let tag = i % 3;
        let n = [4, 6, 3][tag];
        let mut args = [0., 0., 1., 2., 3., 4.];
        let mut m = [1., 0., 0., 1., 0., 0.];
        let mut stop = 0.5;
        let mut c = [0., 0.25, 1., 0.5];
        let mut alpha = 1.;
        let mut ax = 1.;
        let mut ay = 1.;
        // Coordinates, inverse matrix, stop position and four channels,
        // global alpha and both argument positions of unit_angle.
        let cycle = i / 3;
        let slot = cycle / EDGES.len();
        if slot < n + 14 {
            let j = cycle % EDGES.len();
            masks[tag][slot] |= 1 << j;
            if slot < n {
                args[slot] = EDGES[j]
            } else if slot < n + 6 {
                m[slot - n] = EDGES[j]
            } else if slot == n + 6 {
                stop = EDGES[j]
            } else if slot < n + 11 {
                c[slot - n - 7] = narrow[j]
            } else if slot == n + 11 {
                alpha = narrow[j]
            } else if slot == n + 12 {
                ax = narrow[j]
            } else {
                ay = narrow[j]
            }
        } else {
            for arg in &mut args[..n] {
                *arg = value(&mut s);
            }
            if i % 2 == 0 {
                m[next(&mut s) as usize % 6] = value(&mut s);
            }
            ax = value(&mut s) as f32;
            ay = value(&mut s) as f32;
            alpha = [-0., 0., 1., 0.25, 0.5, f32::from_bits(1)][next(&mut s) as usize % 6];
            c = [-0., 0., 1., alpha];
        }
        let kind = match tag {
            0 => Kind::Linear {
                from: [args[0], args[1]],
                to: [args[2], args[3]],
            },
            1 => Kind::Radial {
                from: [args[0], args[1], args[2]],
                to: [args[3], args[4], args[5]],
            },
            _ => Kind::Conic {
                angle: args[0],
                center: [args[1], args[2]],
            },
        };
        let [a, b, d, e, f, g] = m;
        let inverse = Matrix::new(a, b, d, e, f, g);
        let mut q = [0u64; 15];
        q[0] = [30, 31, 33][tag];
        for j in 0..n {
            q[1 + j] = args[j].to_bits();
        }
        q[7..13].copy_from_slice(&m.map(f64::to_bits));
        q[13] = alpha.to_bits() as u64;
        q[14] = (i % 2) as u64;
        let (x, y) = if i % 4 == 0 {
            (next(&mut s) as u32, next(&mut s) as u32)
        } else {
            ((i % 7) as u32, (i % 9) as u32)
        };
        assert_eq!(
            bits(unit_angle(ax, ay)),
            bits(k::cp_angle(ax, ay).unwrap()),
            "angle {i} {ax:?} {ay:?}"
        );
        assert_eq!(
            bits(dither(x, y)),
            bits(k::cp_dither(x, y).unwrap()),
            "dither {i} {x} {y}"
        );
        angles += 1;
        let expected = kind.offset(inverse, x, y);
        let got = f64::from_bits(k::cp_offset(&q, x, y).unwrap());
        assert_eq!(
            expected.map(f64::to_bits),
            (!got.is_nan()).then(|| got.to_bits()),
            "offset {i} {x} {y} {q:016x?}"
        );
        none += usize::from(expected.is_none());
        totals[tag] += 1;
        let mut stops = vec![(stop, c)];
        if slot >= n + 14 {
            if i % 7 == 0 {
                stops.clear()
            } else {
                stops.insert(0, (0., [1., 0., 0.25, 0.]));
                stops.push((1., [0., 1., 0., 1.]));
            }
        }
        let words: Vec<u64> = stops
            .iter()
            .flat_map(|&(t, r)| [t.to_bits(), pack(r[0], r[1]), pack(r[2], r[3])])
            .collect();
        let gradient = Gradient {
            kind,
            inverse,
            stops: stops.into(),
            alpha,
            layer: q[14] != 0,
        };
        let mut dst = [u32::MAX; 4];
        k::cp_sample_gradient(&q, &words, x, y, false, &mut dst).unwrap();
        assert_eq!(
            gradient.color(x, y).map(bits),
            dst.map(|u| bits(f32::from_bits(u))),
            "color {i} {x} {y} {q:016x?} {words:016x?}"
        );
        colors += 1;
        // Rust's clamp requires a nonnegative finite alpha bound. The public
        // recording parser rejects out-of-range colors before shading.
        if (0.0..=1.0).contains(&alpha)
            && c.iter().all(|v| (0.0..=1.0).contains(v))
            && (0.0..=1.0).contains(&stop)
        {
            k::cp_sample_gradient(&q, &words, x, y, true, &mut dst).unwrap();
            assert_eq!(
                gradient.sample(x, y).map(bits),
                dst.map(|u| bits(f32::from_bits(u))),
                "sample {i} {x} {y} {q:016x?} {words:016x?}"
            );
            samples += 1;
        }
    }
    for (mask, n) in masks.iter().zip([4, 6, 3]) {
        assert!(mask[..n + 14].iter().all(|&m| m == (1 << EDGES.len()) - 1));
    }
    let [linear, radial, conic] = totals;
    println!("{seed:x} {linear} {radial} {conic} {none} {angles} {colors} {samples}");
}

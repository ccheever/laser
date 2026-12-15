use exact_game_3d::{Shape, MAX_HEIGHTFIELD_VERTICES};
use exact_game_core::math::sin_cos;
use std::cell::RefCell;
include!("height_functions.rs");
fn save(words: &mut Vec<u32>, args: [u32; 8], samples: &[u32], s: Shape) {
    words.extend(args);
    words.extend([s.vertices.len() as u32, s.indices.len() as u32]);
    let mut hash = 0xcbf29ce484222325u64;
    for v in s.vertices {
        let p = v.position;
        let n = v.normal;
        for word in [
            p.x.to_bits(),
            p.y.to_bits(),
            p.z.to_bits(),
            n.x.to_bits(),
            n.y.to_bits(),
            n.z.to_bits(),
            u32::from_le_bytes(v.colour),
        ] {
            hash = (hash ^ u64::from(word)).wrapping_mul(0x100000001b3);
        }
    }
    for i in s.indices {
        hash = (hash ^ u64::from(i)).wrapping_mul(0x100000001b3);
    }
    words.extend([hash as u32, (hash >> 32) as u32]);
    words.extend(samples);
}
fn main() {
    let mut all = vec![MAX_HEIGHTFIELD_VERTICES as u32];
    for (n, m, w, h, tag) in [
        (36, 36, 120f32, 120f32, 0),
        (4, 4, 4e-6, 4e-6, 1),
        (1, 1, 2., 3., 1),
    ] {
        let samples = RefCell::new(vec![]);
        let s = Shape::heightfield(n, m, w, h, |x, z| {
            let y = if tag == 0 { starter(x, z) } else { tiny(x, z) };
            samples
                .borrow_mut()
                .extend([x.to_bits(), z.to_bits(), y.to_bits()]);
            y
        });
        save(
            &mut all,
            [0, n, m, w.to_bits(), h.to_bits(), 0, 0, 0],
            &samples.into_inner(),
            s,
        );
    }
    for (a, b, n, m, cut) in [
        ([-2e-6, -2e-6], [2e-6, 2e-6], 4, 4, 1e-5),
        ([-8., 5.], [3., 12.], 7, 9, 0.),
        ([2., -3.], [7., 10.], 1, 7, 3.5),
    ] {
        let mut samples = vec![];
        let s = Shape::try_heightfield_bounds(a, b, n, m, cut, |x, z| {
            let y = tiny(x, z) + x * z;
            samples.extend([x.to_bits(), z.to_bits(), y.to_bits()]);
            y
        })
        .unwrap();
        save(
            &mut all,
            [
                1,
                n,
                m,
                a[0].to_bits(),
                a[1].to_bits(),
                b[0].to_bits(),
                b[1].to_bits(),
                cut.to_bits(),
            ],
            &samples,
            s,
        );
    }
    std::fs::write(
        "heights.bin",
        all.into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let mut rows = vec![];
    for (a, b, n, m, cut) in [
        ([1., 0.], [1., 2.], 2, 2, 0.),
        ([0., 0.], [1., 1.], 0, 2, 0.),
        ([0., 0.], [1., 1.], 2, 2, -1.),
        ([0., 0.], [10., 10.], 2048, 2048, 1e-5),
        ([0., 0.], [10., 10.], u32::MAX, 2, 1e-5),
        ([0., 0.], [10., 10.], u32::MAX, u32::MAX, 0.),
        ([-f32::MAX, 0.], [f32::MAX, 1.], 2, 3, 0.),
        ([0., 0.], [f32::from_bits(1), 2.], 4, 4, 0.),
        ([0., 0.], [1., 1.], 2, 2, f32::NAN),
        ([0., 0.], [1., 1.], 2, 0, 0.),
        ([f32::NAN, 0.], [1., 1.], 2, 2, 0.),
        ([0., 0.], [1., f32::INFINITY], 2, 2, 0.),
    ] {
        let err =
            Shape::try_heightfield_bounds(a, b, n, m, cut, |_, _| unreachable!()).unwrap_err();
        let (tag, count) = if err.contains("exceeds cap") {
            (
                4,
                err.split_whitespace()
                    .nth(3)
                    .unwrap()
                    .parse::<u64>()
                    .unwrap(),
            )
        } else if err.contains("min_span") {
            (2, 0)
        } else if err.contains("overflow") {
            (3, 0)
        } else if err.contains("step size") {
            (5, 0)
        } else {
            assert!(err.contains("finite min"));
            (1, 0)
        };
        rows.extend([
            a[0].to_bits(),
            a[1].to_bits(),
            b[0].to_bits(),
            b[1].to_bits(),
            n,
            m,
            cut.to_bits(),
            tag,
            count as u32,
            (count >> 32) as u32,
        ]);
    }
    std::fs::write(
        "height_errors.bin",
        rows.into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}

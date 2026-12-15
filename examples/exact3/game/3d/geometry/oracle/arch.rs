use exact_game_3d::Shape;
use exact_game_core::math::Vec3;
include!("arch_ref.rs");
fn row(
    rows: &mut Vec<u32>,
    kind: u32,
    xyz: [f32; 3],
    w: f32,
    n: u32,
    pairs: &[[f32; 2]],
    shape: Shape,
) {
    let start = rows.len();
    record(rows, kind, xyz, w.to_bits(), n, shape);
    rows.extend(pairs.iter().flatten().map(|x| x.to_bits()));
    assert!(rows.len() <= start + 32);
    rows.resize(start + 32, 0);
}
fn main() {
    let mut rows = vec![];
    let polygon = [[0., 0.], [2., 0.], [2., 1.], [1., 1.], [1., 2.], [0., 2.]];
    let profile = [[0.4, 0.], [0.28, 0.2], [0.22, 0.7], [0.36, 0.9]];
    for (k, (_, s)) in closed().into_iter().enumerate() {
        let (xyz, w, n, p) = match k {
            0 => ([1., 0.8, 0.6], 0.12, 0, &[][..]),
            1 => ([1., 0.7, 1.2], 0., 0, &[][..]),
            2 => ([1.2, 0.9, 1.5], 0.15, 0, &[][..]),
            3 => ([1.8, 2.4, 0.35], 0.5, 16, &[][..]),
            4 => ([0.5, 0., 0.], 0., 6, &polygon[..]),
            _ => ([f32::from_bits(16), 0., 0.], 0., 4, &profile[..]),
        };
        row(&mut rows, k as u32, xyz, w, n, p, s);
    }
    for (a, b, c, w) in [(2., 3., 4., 0.5), (0.25, 0.25, 0.5, 0.24)] {
        let h = Vec3::new(a, b, c);
        row(
            &mut rows,
            0,
            [a, b, c],
            w,
            0,
            &[],
            Shape::beveled_cuboid(h, w),
        );
        row(&mut rows, 1, [a, b, c], 0., 0, &[], Shape::wedge(h));
        row(
            &mut rows,
            2,
            [a, b, c],
            0.,
            0,
            &[],
            Shape::gable_roof(a, b, c, 0.),
        );
    }
    for (h, n) in [(1., 4), (1.00001, 7)] {
        row(
            &mut rows,
            3,
            [2., h, 0.25],
            0.35,
            n,
            &[],
            Shape::arch(2., h, 0.25, 0.35, n),
        );
    }
    let mut reverse = polygon;
    reverse.reverse();
    for p in [&reverse[..], &[[1., 1.], [1., 1.], [1., 2.], [-1., 1.]][..]] {
        row(
            &mut rows,
            4,
            [0.7, 0., 0.],
            0.,
            p.len() as u32,
            p,
            Shape::extrude_polygon(p, 0.7),
        );
    }
    for p in [
        &[[0., 0.], [1., 1.], [0., 2.]][..],
        &[[1., 0.], [1., 0.], [0., 1.]][..],
    ] {
        row(
            &mut rows,
            5,
            [f32::from_bits(7), 0., 0.],
            0.,
            p.len() as u32,
            p,
            Shape::lathe(p, 7),
        );
    }
    std::fs::write(
        "arch.bin",
        rows.into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}

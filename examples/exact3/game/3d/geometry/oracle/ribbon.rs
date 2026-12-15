use exact_game_3d::Shape;
use exact_game_core::math::Vec3;
include!("record.rs");

fn main() {
    let o = Vec3::ZERO;
    let x = Vec3::X;
    let p = Vec3::new;
    let j = p(5., 0., 0.);
    let mut rows = vec![];
    for (w, t, points) in [
        (
            0.5f32,
            0.12f32,
            vec![o, p(3., 0., 0.), p(5., 0., 2.), p(5., 0., 6.)],
        ),
        (0.4, 0.1, vec![o, p(0., 4., 0.)]),
        (
            0.35,
            0.08,
            vec![o, p(0., 0., -2.), p(0., 2., -2.), p(2., 2., -2.)],
        ),
        (0.6, 0.1, vec![o, j, p(0.47, 0., 2.11)]),
        (
            0.35,
            0.12,
            vec![p(-0.3, -0.8, 0.), p(0.2, 0., 0.), p(-0.2, 0.8, 0.)],
        ),
        (0.35, 0.12, vec![o, j, p(0.47, 0., -2.11)]),
        (0.7, 0.3, vec![o, j, p(0.47, 2.11, 0.)]),
        (0.7, 0.3, vec![o, j, p(0.47, -2.11, 0.)]),
        (
            0.15,
            0.27,
            vec![
                o,
                x,
                p(-1., 1., 0.2),
                p(3., 0., -0.3),
                p(1., 4., 2.),
                p(1., 5., 2.),
            ],
        ),
        (
            0.05,
            0.18,
            vec![o, p(0., 2., 0.1), p(0.01, 3., 0.5), p(-2., 1., 1.)],
        ),
        (1., 0.25, vec![o, p(0.0001, 0., 0.)]),
        (0.0001, 0.0002, vec![o, x, p(1., 2., 0.)]),
    ] {
        let start = rows.len();
        let shape = Shape::ribbon(&points, w, t);
        record(&mut rows, 3, [w, t, 0.], points.len() as u32, 0, shape);
        for v in points {
            rows.extend([v.x, v.y, v.z].map(f32::to_bits));
        }
        rows.resize(start + 36, 0);
    }
    std::fs::write(
        "ribbon.bin",
        rows.into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}

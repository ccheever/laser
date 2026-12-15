use exact_game_3d::Shape;
use exact_game_core::math::Vec3;
include!("arch_ref.rs");
fn main() {
    let mut rows = vec![];
    for (blades, r, h) in [(8, 0.35, 0.55), (2, 0.01, 0.02), (32, 1., 1.5)] {
        record(
            &mut rows,
            0,
            [r, h, 0.],
            blades,
            0,
            Shape::grass_tuft(blades, r, h),
        );
    }
    for detail in 1..=3 {
        for seed in [42, 99] {
            record(
                &mut rows,
                1,
                [1.75, 0., 0.],
                detail,
                seed,
                Shape::boulder(1.75, detail, seed),
            );
        }
    }
    for (r, d, s) in [(0.9, 2, 13), (0.00001, 1, u32::MAX), (10000., 1, 0)] {
        record(&mut rows, 1, [r, 0., 0.], d, s, Shape::boulder(r, d, s));
    }
    for (r, h, n, s) in [
        (2., 2.5, 3, 7),
        (2., 2.5, 5, 7),
        (2., 2.5, 8, 7),
        (0.95, 1.4, 5, 27),
        (0.001, 0.01, 4, u32::MAX),
    ] {
        record(&mut rows, 2, [r, h, 0.], n, s, Shape::canopy(r, h, n, s));
    }
    std::fs::write(
        "organic.bin",
        rows.into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}

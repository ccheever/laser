use exact_game_core::math::Vec2;
use exact_game_tiles::*;
fn words(h: TileHit) -> [i32; 11] {
    let t = h.touch;
    [
        h.cell[0],
        h.cell[1],
        t.distance.to_bits() as i32,
        t.depth.to_bits() as i32,
        t.point.x.to_bits() as i32,
        t.point.y.to_bits() as i32,
        t.point.z.to_bits() as i32,
        t.normal.x.to_bits() as i32,
        t.normal.y.to_bits() as i32,
        t.normal.z.to_bits() as i32,
        t.exact as i32,
    ]
}
pub fn vectors() {
    let mut cases = Vec::new();
    let mut add = |op, flags, x, y, h, dx, dy, max| cases.push((op, flags, [x, y, h, dx, dy, max]));
    add(1, 1, 2.5, 4., 0., 0., -1., 8.);
    add(0, 1, 2.5, 0.5, 0.2, 0., 0., 0.);
    add(2, 2, 2.5, -2., 0.25, 0., 6., 0.);
    add(2, 2, 2.5, 3., 0.25, 0., -6., 0.);
    for d in [f32::from_bits(1), f32::MAX, 1.] {
        add(1, 1, -1., 0.5, 0., d, 0., 3.);
    }
    add(1, 1, 0.5, 0.5, 0., 1., 0., 3.);
    add(2, 1, 0.5, 0.5, 0., 1., 0., 0.);
    add(0, 2, 0.5, 0.5, 0.2, 0., 0., 0.);
    add(0, 2, 0.5, 1.25, 0.25, 0., 0., 0.);
    add(1, 1, 0.5, 0.5, 0., 1., 0., 0.);
    add(2, 2, 0.5, 1.25, 0.25, 1., 0., 0.);
    add(1, 2, 0.5, 1., 0., 1., 0., 1.);
    add(1, 1, 1., 2., 0., 0., -1., 3.);
    add(2, 1, 1., 2., 0., 0., -2., 0.);
    for edge in [-4194303., 4194303.] {
        for [x, y] in [[edge, 0.], [0., edge]] {
            add(0, 0, x, y, 0., 0., 0., 0.);
            add(1, 0, x, y, 0., -x, -y, 1.);
            add(2, 0, x, y, 0., 0., 0., 0.);
        }
    }
    let mut seed = 97u32;
    for i in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        add(
            1 + i % 2,
            1 + ((seed >> 8) % 3) as u8,
            (seed % 100) as f32 / 10. - 1.,
            (seed >> 24) as f32 / 32. - 2.,
            if i % 2 == 1 { 0.25 } else { 0. },
            (seed as i16) as f32 / 8192.,
            -4.,
            7.,
        );
    }
    for (i, (op, flags, args)) in cases.into_iter().enumerate() {
        let [x, y, h, dx, dy, max] = args;
        let mut layer = Layer::default();
        layer.fill(
            Rect {
                min: [0, 0],
                max: [8, 1],
            },
            Cell { tile: 1, flags },
        );
        let p = Vec2::new(x, y);
        let half = Vec2::splat(h);
        let m = Vec2::new(dx, dy);
        let hit = match op {
            1 => layer.ray(p, m, max),
            2 => layer.sweep_box(p, half, m),
            _ => None,
        };
        let yes = if op == 0 {
            layer.overlap(p, half)
        } else {
            hit.is_some()
        };
        println!("pub fn test_query_{i}() -> bool:\n\tvar got: FixedArray[i32,67]=fixed_new()");
        let values = args.map(|f| format!("f32_from_bits({})", f.to_bits()));
        let [x, y, h, dx, dy, max] = values;
        println!("\tif gt_replay_query(op: {op},flags: {flags},x: {x},y: {y},h: {h},dx: {dx},dy: {dy},limit: {max},edit state: got.as_mut_slice())!={}: return false",yes as u32);
        if let Some(h) = hit {
            for (index, word) in words(h).iter().enumerate() {
                println!("\tif got[{index}]!= {word}: return false");
            }
        }
        println!("\treturn true");
    }
}

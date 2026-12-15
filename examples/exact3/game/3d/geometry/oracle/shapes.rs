use exact_game_3d::{Shape, Vertex};
use exact_game_core::math::Vec3;
include!("primitives.rs");
fn digest(words: impl Iterator<Item = u32>) -> u64 {
    words.fold(0xcbf29ce484222325, |a, x| {
        (a ^ u64::from(x)).wrapping_mul(0x100000001b3)
    })
}
fn record(all: &mut Vec<u32>, kind: u32, params: [f32; 3], n: u32, m: u32, shape: Shape) {
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    let hash = digest(
        shape
            .vertices
            .iter()
            .flat_map(|v| {
                let p = v.position;
                let normal = v.normal;
                for (j, value) in [p.x, p.y, p.z].into_iter().enumerate() {
                    lo[j] = lo[j].min(value);
                    hi[j] = hi[j].max(value);
                }
                [
                    p.x.to_bits(),
                    p.y.to_bits(),
                    p.z.to_bits(),
                    normal.x.to_bits(),
                    normal.y.to_bits(),
                    normal.z.to_bits(),
                    u32::from_le_bytes(v.colour),
                ]
            })
            .chain(shape.indices.iter().copied()),
    );
    all.push(kind);
    all.extend(params.map(f32::to_bits));
    all.extend([
        n,
        m,
        shape.vertices.len() as u32,
        shape.indices.len() as u32,
    ]);
    all.extend(lo.map(f32::to_bits));
    all.extend(hi.map(f32::to_bits));
    all.extend([hash as u32, (hash >> 32) as u32]);
}
fn main() {
    let mut rows = vec![];
    for (i, (_, shape)) in primitives().into_iter().enumerate() {
        let (p, n) = [
            ([0.5, 1., 1.5], 0),
            ([2., 3., 0.], 0),
            ([0.7, 0., 0.], 16),
            ([0.4, 0.9, 0.], 12),
            ([0.3, 0.6, 0.], 12),
        ][i];
        record(&mut rows, i as u32, p, n, 0, shape);
    }
    record(&mut rows, 5, [0.5, 1., 0.], 16, 0, Shape::cone(0.5, 1., 16));
    record(
        &mut rows,
        6,
        [0.25, 0.75, 0.],
        24,
        0,
        Shape::ring(0.25, 0.75, 24),
    );
    record(
        &mut rows,
        7,
        [1., 0.25, 0.],
        24,
        12,
        Shape::torus(1., 0.25, 24, 12),
    );
    for n in [3, 4, 5, 7, 8, 11, 15, 18] {
        record(&mut rows, 2, [0.7, 0., 0.], n, 0, Shape::sphere(0.7, n));
        record(
            &mut rows,
            3,
            [0.4, 0.9, 0.],
            n,
            0,
            Shape::cylinder(0.4, 0.9, n),
        );
        record(
            &mut rows,
            4,
            [0.3, 0.6, 0.],
            n,
            0,
            Shape::capsule(0.3, 0.6, n),
        );
        record(&mut rows, 5, [0.5, 1., 0.], n, 0, Shape::cone(0.5, 1., n));
        record(
            &mut rows,
            6,
            [0.25, 0.75, 0.],
            n,
            0,
            Shape::ring(0.25, 0.75, n),
        );
        record(
            &mut rows,
            7,
            [1., 0.25, 0.],
            n,
            7,
            Shape::torus(1., 0.25, n, 7),
        );
    }
    std::fs::write(
        "shapes.bin",
        rows.into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let p = Vec3::new(-0.0, f32::from_bits(1), f32::from_bits(0x7fc12345));
    let v = Vertex::new(p, Vec3::Y);
    let mut words = vec![u32::from_le_bytes(v.colour)];
    let c = v.colour([0x12, 0x39, 0x80, 0xfa]);
    let n = c.normal;
    words.extend([c.position.x, c.position.y, c.position.z, n.x, n.y, n.z].map(f32::to_bits));
    words.push(u32::from_le_bytes(c.colour));
    std::fs::write(
        "vertex.bin",
        words
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}

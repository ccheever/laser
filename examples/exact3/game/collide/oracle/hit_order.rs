// Independent expected order from the original Hit::order. Compare the
// entire payload as words, including NaN signs, payloads and signed zeros.
use super::{k, key};
use exact_game_collide::{Hit, Part};
use exact_game_core::{math::Vec3, Entity};

fn pack(h: &Hit, ordinal: u32) -> k::CoHitRow {
    k::CoHitRow {
        entity: key(h.entity),
        part: h.part.map_or(0, Part::bits),
        has_part: h.part.is_some() as u32,
        distance: h.distance.to_bits(),
        px: h.point.x.to_bits(),
        py: h.point.y.to_bits(),
        pz: h.point.z.to_bits(),
        nx: h.normal.x.to_bits(),
        ny: h.normal.y.to_bits(),
        nz: h.normal.z.to_bits(),
        depth: h.depth.to_bits(),
        exact: h.exact as u32,
        ordinal,
    }
}

pub fn compare() {
    let special = [
        0, 0x8000_0000, 1, 0x8000_0001, 0x7f80_0000, 0xff80_0000,
        0x7fc0_0042, 0xffc0_0042, 0x7f80_0001, 0xff80_0001,
    ];
    let mut state = 0xd089_e3e2u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    // Include empty, singleton and non-power-of-two heaps. Every float
    // channel cycles through the entire special corpus before random draws.
    for size in [0, 1, 2, 3, 7, 31, 257, 65_235] {
        let mut reference = Vec::with_capacity(size);
        for i in 0..size {
            let words: [f32; 8] = std::array::from_fn(|axis| {
                let bits = if i < special.len() || (axis == 0 && i % 4 != 0) {
                    special[(i + axis) % special.len()]
                } else {
                    next()
                };
                f32::from_bits(bits)
            });
            let [d, x, y, z, a, b, c, depth] = words;
            let e = Entity { index: next() % 5, generation: next() % 3 };
            let mut hit = Hit::new(e, d, Vec3::new(x, y, z), Vec3::new(a, b, c), depth);
            hit.part = match next() % 3 {
                0 => None,
                1 => Some(Part::index(next() % 7)),
                _ => Some(Part::cell([next() as i32, next() as i32])),
            };
            hit.exact = next() & 1 == 0;
            reference.push((i as u32, hit));
        }
        let mut rows: Vec<_> = reference.iter().map(|(_, h)| pack(h, u32::MAX)).collect();
        reference.sort_by(|(_, a), (_, b)| a.order(b));
        assert!(k::co_sort_hits(&mut rows).unwrap());
        for (i, ((ordinal, h), got)) in reference.iter().zip(rows).enumerate() {
            assert_eq!(got, pack(h, *ordinal), "size {size}, slot {i}");
        }
    }
}

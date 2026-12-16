//! Exercise the exact record ABI and scalar inputs the world hash misses.
use game_k::game as k;

fn channel(a: u8, b: u8, t: f32) -> u8 {
    // Pinned game/math/src/mix.rs, including NaN handling and tie rounding.
    let w = (t.max(0.0).min(1.0) * 256.0 + 0.5) as u32;
    ((u32::from(a) * (256 - w) + u32::from(b) * w + 128) >> 8) as u8
}

#[test]
fn channel_boundaries_and_phase() {
    for weight in 0..256 {
        let tie = (weight as f32 + 0.5) / 256.0;
        for t in [
            tie.next_down(),
            tie,
            tie.next_up(),
            f32::NAN,
            -0.0,
            f32::INFINITY,
            -2.0,
        ] {
            for (a, b) in [(0, 255), (255, 0), (1, 254), (weight as u8, 131)] {
                let expected = channel(a, b, t);
                assert_eq!(k::game_channel(a, b, t).unwrap(), expected);
                let rgba = k::game_colour(u32::from(a) * 0x01010101, u32::from(b) * 0x01010101, t)
                    .unwrap();
                assert_eq!(rgba, u32::from(expected) * 0x01010101);
            }
        }
    }
    for a in [
        -0.0f32,
        0.0,
        f32::MAX,
        -f32::MAX,
        f32::NEG_INFINITY,
        f32::from_bits(1),
    ] {
        assert_eq!(
            k::game_lerp(a, f32::NAN, -0.0).unwrap().to_bits(),
            a.to_bits()
        );
        assert_eq!(
            k::game_lerp(f32::NAN, a, 1.0).unwrap().to_bits(),
            a.to_bits()
        );
    }
}

#[test]
#[ignore = "all binary32 interpolation phases"]
fn all_phases() {
    for bits in 0..=u32::MAX {
        let t = f32::from_bits(bits);
        assert_eq!(
            k::game_channel(0, 255, t).unwrap(),
            channel(0, 255, t),
            "{bits:08x}"
        );
    }
}

#[test]
fn pointer_edges_and_held_keys() {
    let coords = [
        i32::MIN,
        i32::MIN + 1,
        -13,
        -12,
        -1,
        0,
        1,
        12,
        13,
        i32::MAX - 1,
        i32::MAX,
    ];
    for a in coords {
        for b in coords {
            for dead in [0, 12, i32::MAX] {
                let d = i64::from(b) - i64::from(a);
                let touch = i32::from(d > i64::from(dead)) - i32::from(d < -i64::from(dead));
                assert_eq!(k::game_drag(a, b, dead).unwrap(), touch);
                for left in [false, true] {
                    for right in [false, true] {
                        let dir = if left || right {
                            i32::from(right) - i32::from(left)
                        } else {
                            touch
                        };
                        assert_eq!(k::game_direction(left, right, touch).unwrap(), dir);
                        assert_eq!(k::game_steer(-1.0, dir).unwrap(), -1.0 + dir as f32 * 0.25);
                    }
                }
            }
        }
    }
}

#[test]
fn mover_partitions() {
    for bodies in [1u32, 31, 32, 33, 64, 511, 1024, u32::MAX] {
        for movers in [0, 1, 2, 3, bodies, u32::MAX] {
            for i in (0..bodies.min(2048)).chain([bodies - 1]) {
                for clustered in [false, true] {
                    let expected = if clustered {
                        (i < bodies.checked_div(movers).unwrap_or(0)).then_some(i)
                    } else {
                        (movers > 0 && i % movers == 0).then(|| i / movers)
                    };
                    assert_eq!(
                        k::game_mover(i, bodies, movers, clustered).unwrap(),
                        expected.unwrap_or(u32::MAX)
                    );
                }
            }
        }
    }
}

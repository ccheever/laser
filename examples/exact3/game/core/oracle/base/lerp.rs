use exact_game_core::{math::Quat, Curve, Phase, Tick, Track};

fn main() {
    for curve in [Curve::Linear, Curve::EaseIn, Curve::EaseOut, Curve::EaseInOut, Curve::Step] {
        let q = Track {
            value: Quat { x: -0.0, y: 0.0, z: 2.0, w: 0.0 },
            target: Quat { x: 0.0, y: 0.0, z: -1.0, w: 1.0 },
            start: Tick(u32::MAX.into()),
            phase: Phase::from_bits(16384),
            ticks: 3,
            curve,
        };
        let c = Track {
            value: [0u8, 255],
            target: [255u8, 1],
            start: q.start,
            phase: q.phase,
            ticks: q.ticks,
            curve,
        };
        for full in [false, true] {
            for offset in 0..6 {
                let t = Tick(u64::from(u32::MAX) - 1 + offset);
                let f = f32::from_bits(0x3e800101);
                let v = if full { q.at_fraction(t, f) } else { q.at(t, f) };
                let xy = if full { c.at_fraction(t, f) } else { c.at(t, f) };
                for word in [v.x.to_bits(), v.y.to_bits(), v.z.to_bits(), v.w.to_bits(),
                             u32::from(xy[0]), u32::from(xy[1])] {
                    println!("{word}");
                }
            }
        }
    }
}

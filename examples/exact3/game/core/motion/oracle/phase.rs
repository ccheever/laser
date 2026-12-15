include!("phase_input.rs");

fn push(bytes: &mut Vec<u8>, values: &[u32]) {
    for w in values {
        bytes.extend(w.to_le_bytes());
    }
}

// Per-call projection at the sampling boundary. Fields and normalization
// remain in Looks and game-math, including shortest-arc quaternions.
fn fraction<T>(bytes: &mut Vec<u8>, tr: &Track<T>, tick: Tick, phase: f32, full: bool) {
    use exact_game_core::sampling::*;
    let (a, b) = (tick.0 as u32, (tick.0 >> 32) as u32);
    let (c, d) = (tr.start.0 as u32, (tr.start.0 >> 32) as u32);
    let (k, p) = (tr.curve as u32, u32::from(tr.phase.bits()));
    let f = exact_track_fraction(a, b, phase, c, d, p, tr.ticks, k, full);
    push(
        bytes,
        &[
            a,
            b,
            phase.to_bits(),
            c,
            d,
            p,
            tr.ticks,
            k,
            full as u32,
            f.to_bits(),
            exact_track_ease(k, f).to_bits(),
        ],
    );
}

fn check_retarget<T: Bits>(
    bytes: &mut Vec<u8>,
    old: Track<T>,
    now: Tick,
    phase: Phase,
    to: T,
    new_ticks: u32,
    _: &str,
) {
    let moved = old.retarget(now, phase, to, new_ticks);
    fraction(bytes, &old, now, phase.as_f32(), false);
    fraction(bytes, &moved, now, phase.as_f32(), false);
    if old.curve != Curve::Step {
        let (before, after) = adjacent(now, phase);
        fraction(bytes, &old, before.0, before.1.as_f32(), false);
        fraction(bytes, &moved, after.0, after.1.as_f32(), false);
    }
}

fn main() {
    let mut bytes = Vec::new();
    for curve in [
        Curve::Linear,
        Curve::EaseIn,
        Curve::EaseOut,
        Curve::EaseInOut,
        Curve::Step,
    ] {
        exact_retargets::<f32>(&mut bytes, curve);
        exact_retargets::<Vec2>(&mut bytes, curve);
        exact_retargets::<Vec3>(&mut bytes, curve);
        exact_retargets::<[f32; 4]>(&mut bytes, curve);
        exact_retargets::<Quat>(&mut bytes, curve);
        fraction(
            &mut bytes,
            &Track {
                start: Tick(7),
                curve,
                ..Track::constant(0.)
            },
            Tick(7),
            0.,
            false,
        );
    }
    for duration in [1 << 20, 1 << 24, 1 << 25, 1 << 31] {
        for elapsed in [1, duration / 3, duration / 2, duration - 1] {
            for (value, target) in [(1.0e8f32, 1.), (-1.0e8, 3.), (16_777_216., -7.)] {
                fraction(
                    &mut bytes,
                    &Track {
                        value,
                        target,
                        ticks: duration,
                        ..Track::constant(0.)
                    },
                    Tick(elapsed as u64),
                    0.,
                    false,
                );
            }
        }
    }
    for (start, ticks, bits, curve, tick, at, full) in [
        (0, 1, 0, Curve::Linear, 0, 1. / 800., true),
        (0, 512, 1, Curve::Step, 512, 0., false),
        (3, 8, 0, Curve::EaseInOut, 6, 0x5a5a as f32 / 65536., false),
        (0, 1, 0, Curve::EaseInOut, 0, 0.5, false),
        (10, 5, 32768, Curve::Linear, 15, 0., false),
        (10, 5, 32768, Curve::Linear, 15, 0.5, false),
    ] {
        fraction(
            &mut bytes,
            &Track {
                value: 0.,
                target: 1.,
                start: Tick(start),
                phase: Phase::from_bits(bits),
                ticks,
                curve,
            },
            Tick(tick),
            at,
            full,
        );
    }
    std::fs::write("phase.bin", bytes).unwrap();

    // Run-length representation of the boundary vectors. Check that the
    // stock crate returns the same four answers throughout each range.
    let mut ranges = String::new();
    for ticks in DURATIONS {
        for curve in [
            Curve::Linear,
            Curve::EaseIn,
            Curve::EaseOut,
            Curve::EaseInOut,
            Curve::Step,
        ] {
            let mut answer = None;
            for bits in 0..=u16::MAX {
                let t = Track {
                    value: 0f32,
                    target: 1.,
                    start: Tick(3),
                    phase: Phase::from_bits(bits),
                    ticks,
                    curve,
                };
                let at = t.phase.as_f32();
                let end = 3 + u64::from(ticks);
                let mut row = [
                    t.at(Tick(end), at).to_bits(),
                    t.at(Tick(3), at).to_bits(),
                    0,
                    0,
                ];
                if bits != 0 {
                    row[2] = t.at(Tick(3), Phase::from_bits(bits - 1).as_f32()).to_bits();
                }
                if curve == Curve::Step {
                    row[3] = t
                        .at(
                            Tick(end - u64::from(bits == 0)),
                            Phase::from_bits(bits.wrapping_sub(1)).as_f32(),
                        )
                        .to_bits();
                }
                if let Some(prev) = answer {
                    assert_eq!(row, prev);
                }
                answer = Some(row);
            }
            let [end, start, prior, step] = answer.unwrap();
            ranges += &format!("{ticks} {} {end} {start} {prior} {step}\n", curve as u32);
        }
    }
    std::fs::write("ranges.txt", ranges).unwrap();
}

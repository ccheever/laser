// Same generated inputs drive the pinned macros and the integration adapter.
#![allow(dead_code, unused_macros, unused_imports)]
use exact_android_shell::{
    Input, Insets, KeySample, PadAxisSample, PadButtonSample, Phase, PointerSample, RawViewFacts,
};
mod ash {
    include!(concat!(env!("ASH_ABI"), "/shell.rs"));
}
include!(concat!(env!("ASH_ABI"), "/motion-input.rs"));
mod original {
    use super::*;
    include!(concat!(env!("ASH_ABI"), "/original-motion.rs"));
}
include!(concat!(env!("ASH_ABI"), "/event_fixture.rs"));
mod candidate {
    use super::*;
    include!(concat!(env!("ASH_ABI"), "/candidate-motion.rs"));
    include!("adapter/events.rs");
    pub fn check(
        k: super::Key,
        world: bool,
        connected: bool,
        decisions: u32,
    ) -> (bool, Option<i32>, Option<Input>) {
        let mut claimed = None;
        let mut submitted = None;
        let mut claims = |code| {
            claimed = Some(code);
            decisions & 1 != 0
        };
        let mut send = |item| {
            submitted = Some(item);
            decisions & 2 != 0
        };
        let accepted = if world {
            decode_world_key!(k, connected, claims, send)
        } else {
            decode_key!(k, claims, send)
        };
        (accepted, claimed, submitted)
    }
}
mod events {
    use super::*;
    include!(concat!(
        env!("RUST_TREE"),
        "/android/shell/src/android/events.rs"
    ));

    pub fn check(next: &mut impl FnMut() -> u32) {
        let bits = next();
        let connected = bits & 4 != 0;
        let source = match bits >> 30 {
            0 => next() as i32,
            1 => next() as i32 & !CONTROLLER_SOURCE_BITS,
            2 => 0x01000010,
            _ => 0x401,
        };
        let k = Key {
            source,
            action: (next() % 5) as i32 - 1,
            device_id: next() as i32,
            key_code: match next() % 4 {
                0 => next() as i32,
                1 => 19 + (next() % 5) as i32,
                _ => 95 + (next() % 17) as i32,
            },
            scan_code: next() as i32,
            repeat_count: match next() % 3 {
                0 => 0,
                1 => 1,
                _ => next() as i32,
            },
            event_time: ((next() as i64) << 32) | next() as i64,
            flags: next(),
        };
        for world in [false, true] {
            let mut claimed = None;
            let mut submitted = None;
            let mut claims = |code| {
                claimed = Some(code);
                bits & 1 != 0
            };
            let mut send = |item| {
                submitted = Some(item);
                bits & 2 != 0
            };
            let accepted = if world {
                decode_world_key!(k, connected, claims, send)
            } else {
                decode_key!(k, claims, send)
            };
            assert_eq!(
                (accepted, claimed, submitted),
                candidate::check(k, world, connected, bits),
                "world={world} source={source} bits={bits} action={} device={} key={} scan={} repeat={} time={} flags={}",
                k.action,k.device_id,k.key_code,k.scan_code,k.repeat_count,k.event_time,k.flags
            );
        }
        let values: [u32; 24] = std::array::from_fn(|_| match next() % 9 {
            0 => 0,
            1 => 0x80000000,
            2 => 0x7f800000,
            3 => 0x7fc00001,
            4 => 0xff800000,
            5 => 1,
            _ => next(),
        });
        macro_rules! axes {
            ($decode:path) => {{
                let mut reads = Vec::new();
                let mut out = Vec::new();
                let accepted = $decode(
                    source,
                    connected,
                    k.device_id,
                    k.event_time as u64,
                    |axis| {
                        reads.push(axis);
                        f32::from_bits(values[axis as usize])
                    },
                    |input| {
                        let Input::PadAxis(a) = input else { panic!() };
                        out.push((a.device, a.at_ns, a.axis, a.value.to_bits()));
                        bits & (8 << a.axis) != 0
                    },
                );
                (accepted, reads, out)
            }};
        }
        assert_eq!(
            axes!(decode_pad_axes),
            axes!(candidate::decode_pad_axes),
            "source={source} bits={bits} device={} time={} values={values:?}",
            k.device_id,
            k.event_time
        );
        let kind = (next() % 10) as i32 - 1;
        let index = if bits & 1024 != 0 {
            next() as usize
        } else {
            (next() % 6) as usize
        };
        let n = next() % 6;
        macro_rules! motion {
            ($m:ident) => {{
                let mut posted = None;
                let ok = $m::motion(
                    $m::MotionAction::new(kind, index, k.flags),
                    k.event_time as u64,
                    (0..n).map(|i| {
                        (
                            k.device_id.wrapping_add(i as i32),
                            f32::from_bits(values[i as usize * 2]),
                            f32::from_bits(values[i as usize * 2 + 1]),
                        )
                    }),
                    |input| {
                        let bits_of = |p: PointerSample| {
                            (
                                p.id,
                                p.phase,
                                p.at_ns,
                                p.x_px.to_bits(),
                                p.y_px.to_bits(),
                                p.density.to_bits(),
                                p.primary,
                            )
                        };
                        posted = Some(match input {
                            MotionInput::Moves(rows) => (
                                0,
                                false,
                                0,
                                rows.into_iter().map(bits_of).collect::<Vec<_>>(),
                            ),
                            MotionInput::Cancel { at_ns, samples } => {
                                (1, false, at_ns, samples.into_iter().map(bits_of).collect())
                            }
                            MotionInput::Sample(Input::Pointer(p), fresh) => {
                                (2, fresh, 0, vec![bits_of(p)])
                            }
                            MotionInput::Sample(Input::Cancel { at_ns }, fresh) => {
                                (3, fresh, at_ns, vec![])
                            }
                            _ => unreachable!(),
                        });
                        bits & 32 != 0
                    },
                );
                (ok, posted)
            }};
        }
        assert_eq!(
            motion!(original),
            motion!(candidate),
            "kind={kind} index={index} n={n} bits={bits} device={} scan={} flags={} time={}",
            k.device_id,
            k.scan_code,
            k.flags,
            k.event_time
        );
    }
}
fn main() {
    let mut state = 0x8546_d321u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let n = 1_000_000;
    for i in 0..n {
        events::check(&mut next);
        let sides: [[u32; 4]; 4] = std::array::from_fn(|_| std::array::from_fn(|_| next() % 1024));
        let raw = RawViewFacts {
            width_px: if i < 6 { 640 } else { next() % 10000 },
            height_px: if i < 6 { 480 } else { next() % 10000 },
            density: f32::from_bits(
                [0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc00001, 1]
                    .get(i)
                    .copied()
                    .unwrap_or_else(&mut next),
            ),
            status: Insets(sides[0]),
            navigation: Insets(sides[1]),
            caption: Insets(sides[2]),
            cutout: Insets(sides[3]),
        };
        let expected = raw.derive().map(|v| {
            [
                v.pixels[0],
                v.pixels[1],
                v.density.to_bits(),
                v.points[0].to_bits(),
                v.points[1].to_bits(),
                v.safe_area[0].to_bits(),
                v.safe_area[1].to_bits(),
                v.safe_area[2].to_bits(),
                v.safe_area[3].to_bits(),
            ]
        });
        let mut out = [0; 9];
        let ok = ash::ash_derive(
            raw.width_px,
            raw.height_px,
            raw.density.to_bits(),
            sides.as_flattened(),
            &mut out,
        )
        .unwrap();
        assert_eq!(expected, ok.then_some(out), "view={raw:?}");
    }
    println!(r#"{{"keyboard":{n},"world_key":{n},"joystick":{n},"motion":{n},"view":{n}}}"#);
}

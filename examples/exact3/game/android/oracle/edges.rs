use super::k;
use exact_game_android::*;
use exact_game_core::PointerPhase;
use exact_game_host::{HostTime, WallTime};
use exact_game_hosted::DeviceEvent;
use exact_game_input::GamepadAxis;
use exact_game_mount::Posted;
use exact_game_session::Pad;

// Normalize NaN payloads only. Signed zeros stay distinct.
fn bits32(x: f32) -> u32 {
    if x.is_nan() {
        f32::NAN.to_bits()
    } else {
        x.to_bits()
    }
}
fn bits64(x: f64) -> u64 {
    if x.is_nan() {
        f64::NAN.to_bits()
    } else {
        x.to_bits()
    }
}

pub fn floats() {
    let vals = [
        0.,
        -0.,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        f32::from_bits(1),
        -f32::from_bits(1),
        1.,
        2.,
        -3.,
        f32::MAX,
    ];
    let mut cases = 0;
    for (i, &density) in vals.iter().enumerate() {
        for (j, &x) in vals.iter().enumerate() {
            for (l, &y) in vals.iter().enumerate() {
                let at = HostTime(4);
                let safe = std::array::from_fn(|b| vals[(i + j + l + b) % vals.len()]);
                let f = host_facts(exact_android_shell::ViewFacts {
                    pixels: [0; 2],
                    points: [x, y],
                    density,
                    safe_area: safe,
                });
                let got =
                    k::ga_host_facts(x, y, density, safe[0], safe[1], safe[2], safe[3]).unwrap();
                assert_eq!(
                    [got.x, got.y, got.scale, got.top, got.right, got.bottom, got.left].map(bits32),
                    [
                        f.points[0],
                        f.points[1],
                        f.scale,
                        f.safe[0],
                        f.safe[1],
                        f.safe[2],
                        f.safe[3]
                    ]
                    .map(bits32),
                    "{i} {j} {l}"
                );
                let Posted::Device {
                    event: DeviceEvent::Pointer(p),
                    ..
                } = posted(AndroidEvent::Pointer {
                    at,
                    phase: PointerPhase::Down,
                    points: [x, y],
                })
                else {
                    panic!()
                };
                let kp = k::ga_pointer(x, y).unwrap();
                assert_eq!([kp.x, kp.y].map(bits64), p.at.map(bits64), "{i} {j} {l}");
                let axis = GamepadAxis::ALL[(i + l) % 6];
                let Posted::Device {
                    event: DeviceEvent::Pad(_, Pad::Axis(_, out)),
                    ..
                } = posted(AndroidEvent::PadAxis {
                    at,
                    device: 4,
                    axis,
                    value: x,
                })
                else {
                    panic!()
                };
                assert_eq!(
                    bits32(f32::from_bits(
                        k::ga_axis(axis as u32, x.to_bits()).unwrap()
                    )),
                    bits32(out),
                    "{i} {j} {l}"
                );
                let mut a = AndroidInputAdapter::new(density);
                let mut s = k::ga_input(density).unwrap();
                let mut q = [k::GaEvent::default(); 65];
                let mut pads = [0; 130];
                a.set_resumed(true, at, WallTime(1));
                a.set_window_focused(true, at, WallTime(1));
                for op in [1, 2] {
                    k::ga_focus(&mut s, &mut q, &mut pads, op, true, 4, 1).unwrap();
                }
                for (n, action) in [
                    AndroidMotionAction::Down,
                    AndroidMotionAction::Move,
                    AndroidMotionAction::Move,
                    AndroidMotionAction::Up,
                ]
                .into_iter()
                .enumerate()
                {
                    let time = n as u64 + 1;
                    let (u, v) = if n == 2 { (y, x) } else { (x, y) };
                    a.on_touch_batch(&AndroidTouchBatch {
                        action,
                        timestamp_ns: time,
                        current: vec![AndroidMotionSample {
                            pointer_id: 0,
                            x_px: u,
                            y_px: v,
                            timestamp_ns: time,
                        }],
                        history: vec![],
                    });
                    k::ga_touch(
                        &mut s,
                        &mut q,
                        &[],
                        &[k::GaSample {
                            time,
                            id: 0,
                            x: u,
                            y: v,
                        }],
                        0,
                        1,
                        [0, 1, 1, 2][n],
                        0,
                        time,
                        4,
                    )
                    .unwrap();
                }
                let events = a.drain();
                assert_eq!(events.len(), s.n as usize, "{i} {j} {l}");
                for (event, row) in events.iter().zip(q.iter()) {
                    let AndroidEvent::Pointer { phase, points, .. } = event else {
                        panic!()
                    };
                    assert_eq!(
                        *phase,
                        [
                            PointerPhase::Down,
                            PointerPhase::Move,
                            PointerPhase::Up,
                            PointerPhase::Cancel
                        ][row.tag as usize]
                    );
                    assert_eq!(
                        points.map(bits32),
                        [row.x, row.y].map(bits32),
                        "{i} {j} {l}"
                    );
                }
                cases += 1;
            }
        }
    }
    println!("host facts, pointer, axis and motion float combinations {cases}");
}

// Compare both runtime strings at equal length, at each mismatch
// position and across shorter/longer inputs, including interior NUL.
pub fn names() {
    let mut cases = 0;
    for candidate in [
        "",
        "a",
        "a\0b",
        "λ",
        "drift",
        "greybox",
        "ê\n😀",
        "a relatively long game name 12345",
    ] {
        let registration = Registered {
            name: std::hint::black_box(candidate),
            hosted: |_, _| unreachable!(),
            bundle_sha256: None,
            hosted_with_assets: None,
        };
        let prefix: String = candidate.chars().skip(1).collect();
        let mut queries = vec![candidate.to_string(), prefix, format!("{candidate}!")];
        for i in 0..candidate.chars().count() {
            queries.push(
                candidate
                    .chars()
                    .enumerate()
                    .map(|(pos, c)| if i == pos { '#' } else { c })
                    .collect(),
            );
        }
        for word in queries {
            for named in [true, false] {
                let query = named.then_some(word.as_str());
                let expected = chosen(&[registration], query).is_ok();
                let got =
                    k::ga_choose(word.as_bytes(), registration.name.as_bytes(), named).unwrap();
                assert_eq!(got, expected, "candidate={candidate:?} query={query:?}");
                cases += 1;
            }
        }
    }
    println!("runtime registration equality {cases}");
}

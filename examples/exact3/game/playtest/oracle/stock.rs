use exact_game_playtest::*;
use std::fmt::Write;

fn emit(group: &str, data: &[u8]) {
    let mut s = String::new();
    for b in data {
        write!(s, "{b:02x}").unwrap();
    }
    println!("{group} {s}");
}

fn codec(src: &[u8], decode: bool) {
    let mut row = vec![decode as u8];
    let res = if decode {
        base64_decode(std::str::from_utf8(src).unwrap())
    } else {
        Ok(base64_encode(src).into_bytes())
    };
    let (err, data) = match res {
        Ok(v) => (0, v),
        Err(PlaytestError::InputRefused(m)) => (
            match &m[..] {
                "invalid base64 length" => 2,
                "invalid base64 character" => 3,
                "invalid base64 padding" => 4,
                _ => panic!("{m}"),
            },
            Vec::new(),
        ),
        _ => panic!(),
    };
    row.push(err);
    row.extend((u32::try_from(src.len()).unwrap()).to_le_bytes());
    row.extend(src);
    row.extend(data);
    emit("codec", &row);
}

mod input_wire { include!("adapter/wire.rs"); }
mod drive_wire { include!("wire.rs"); }
fn main() {
    drive_wire::run();
    round_vectors();
    let limits = [DEFAULT_MAX_STEP_BUDGET, MAX_STOP_DEPTH as u64, MAX_CHECKPOINTS as u64,
        MAX_EVENTS_RETAINED as u64, MAX_JSON_LINE_BYTES as u64, MAX_JSON_DEPTH as u64,
        MAX_GESTURE_ID_BYTES as u64, MAX_RETIRED_GESTURES as u64, MAX_LOOK_OWNERS_REPORTED as u64];
    emit("limits", &limits.into_iter().flat_map(u64::to_le_bytes).collect::<Vec<_>>());
    pixel::run();
    json::run();
    messages::run();
    looks();
    game::gestures();
    game::leases::run();
    game::advance::run();
    game::advance::directory();
    game::advance::schedules();
    game::advance::dispatch();
    game::commands::run();
    game::commands::protocol();
    game::stream::run();
    game::formatted::run();
    let fixture = include_str!(concat!(env!("PLAYTEST"), "/tests/stdio_and_interop.rs"));
    let corrupt = fixture
        .split("base64_encode(b\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    codec(corrupt.as_bytes(), false);
    for s in [
        "",
        "AAAA",
        "x",
        "/w==",
        "AB==CD==",
        "azD=",
        "\r\nY Q=\t=",
        "aa=a",
        "=aaa",
        "a=aa",
        "aa!!",
        "aaa!",
        "!",
        "éé",
        "\x0bxxx",
    ] {
        codec(s.as_bytes(), true);
    }
    let mut seed = 0x5eedu32;
    for n in 0..32 {
        let v: Vec<_> = (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 24) as u8
            })
            .collect();
        codec(&v, false);
        codec(base64_encode(&v).as_bytes(), true);
    }
}

mod types {
    pub use exact_game_playtest::*;
}
mod wire {
    include!("adapter/looks.rs");
}
mod original {
    include!(concat!(env!("WORK"), "/actionability.rs"));
}
fn looks() {
    use exact_game_core::{Entity, Owner};
    use std::rc::Rc;
    let mut snap: LookSnapshot = include!(concat!(env!("WORK"), "/snapshot.rs"));
    selection::run(snap.clone());
    let targets: Vec<_> = snap.seen.iter().map(|s| s.owner.clone()).collect();
    let original_snap = snap.clone();
    for mode in 0..12 {
        for target in std::iter::once(None).chain(targets.iter().map(Some)) {
            let cap = [128, 1, 0, 4, 10, 9, 10, 10, 10, 10, 8, 8][mode];
            let (rows, truncated) = match target {
                Some(t) => (
                    original::resolve_owner_actionability(&snap, t)
                        .into_iter()
                        .collect(),
                    false,
                ),
                None => original::group_owner_actionability(&snap, cap),
            };
            let src = wire::pack(&snap, if target.is_some() { 1 } else { cap }, target);
            let mut row = (u32::try_from(src.len()).unwrap()).to_le_bytes().to_vec();
            row.extend(src);
            row.extend((truncated as u32).to_le_bytes());
            for v in rows {
                let index = snap.seen.iter().position(|s| s.owner == v.owner).unwrap();
                row.extend((index as u32).to_le_bytes());
                let flags = v.actionable as u32
                    | ((v.occlusion_checked as u32) << 1)
                    | ((v.occluded as u32) << 2);
                row.extend(flags.to_le_bytes());
                for x in v.rect_px.into_iter().chain(v.action_point_px.unwrap_or_default()) {
                    row.extend(x.to_le_bytes());
                }
                row.extend((u32::try_from(v.occluded_by.len()).unwrap()).to_le_bytes());
                let mut covers = snap.seen.iter().flat_map(|s| &s.occluded_by).enumerate();
                for pair in v.occluded_by {
                    row.extend((covers.find(|(_, p)| **p == pair).unwrap().0 as u32).to_le_bytes());
                }
            }
            emit("owners", &row);
        }
        match mode {
            0 => {
                snap.seen[1].visible_point_px = Some([f32::NAN, 1.]);
                snap.seen[1].rect_px = [-20., -50., 300., 250.];
            }
            1 => {
                snap.seen[1].visible_pixels = Some(0);
                snap.seen[1].occluded_by.push((targets[2].clone(), 123));
            }
            2 => {
                snap.seen[0].visible_pixels = None;
                snap.seen[1].visible_pixels = None;
                snap.seen[4].rect_px = [2., 4., 2., 5.];
            }
            3 => {
                snap.seen[0].visible_pixels = Some(1);
                snap.seen[0].visible_point_px = Some([17., 21.]);
            }
            4 => {
                snap.seen[0].rect_px = [f32::INFINITY, 1., 2., 3.];
                snap.seen[0].visible_point_px = None;
            }
            5 => snap.seen[2].rect_px = [-7., -6., -4., -3.],
            6 => {
                snap.seen[0].rect_px = [-0.0, -0.0, 6., 4.];
                snap.seen[1].rect_px = [0.0, 0.0, 4., 6.];
            }
            7 => {
                snap.seen[0].rect_px = [0.0, 0.0, 0.0, -0.0];
                snap.seen[1].rect_px = [-0.0, -0.0, -0.0, 0.0];
            }
            9 => {
                snap = original_snap.clone();
                snap.seen.truncate(2);
                snap.seen[0].owner = Owner::Entity(Entity { index: 1, generation: 1 });
                snap.seen[1].owner = Owner::Instance { scope: (1, 1), key: Rc::from(&[][..]) };
            }
            10 => snap.seen[1].owner = snap.seen[0].owner.clone(),
            _ => snap.seen.clear(),
        }
    }
}

mod game {
    pub mod commands {
        use super::*;
        include!("commands.rs");
    }
    pub mod formatted {
        use super::*;
        include!("render.rs");
    }
    pub mod stream {
        use super::*;
        include!("stream.rs");
    }
    pub mod advance {
        use super::*;
        include!("clock.rs");
    }
    pub mod leases {
        use super::*;
        include!("lease.rs");
    }
    use exact_game_playtest::*;
    include!(concat!(env!("WORK"), "/game.rs"));
    include!(concat!(env!("WORK"), "/flick.rs"));
    pub fn gestures() {
        for flags in 0u32..16 {
            for hz in [0.0, 60.0, 1.0e120] {
                for ms in [-1.0, 0.0, 0.01, 100.0] {
                    let mut row = flags.to_le_bytes().to_vec();
                    let from = [100., 100.];
                    let pair = [600., 0.];
                    let result = resolve_flick_params(
                        from,
                        (flags & 1 != 0).then_some(pair),
                        (flags & 2 != 0).then_some(pair),
                        (flags & 4 != 0).then_some(6),
                        (flags & 8 != 0).then_some(ms),
                        hz,
                    );
                    row.extend(hz.to_le_bytes());
                    row.extend(ms.to_le_bytes());
                    if let Err(PlaytestError::InvalidScale(msg)|PlaytestError::InvalidJson(msg))=&result{
                        let code=match msg.as_bytes()[..3] {
                            [b't',..]=>1, [b'd',..]=>3, [b'f',..]=>5,
                            _ if msg.contains("steps")=>2,_=>4,
                        };
                        let mut v=vec![code];
                        v.extend(msg.as_bytes());
                        super::emit("flick_reason",&v);
                    }
                    match result {
                        Ok(([x, y], n)) => {
                            row.push(0);
                            row.extend(n.to_le_bytes());
                            row.extend(x.to_le_bytes());
                            row.extend(y.to_le_bytes());
                        }
                        Err(PlaytestError::InvalidScale(s)) => {
                            row.push(if s.contains("tick_hz") { 1 } else { 3 })
                        }
                        Err(PlaytestError::InvalidJson(s)) => row.push(if s.contains("steps") {
                            2
                        } else if s.contains("not both") {
                            4
                        } else {
                            5
                        }),
                        Err(PlaytestError::NonFiniteInput(_)) => row.push(7),
                        _ => unreachable!(),
                    }
                    super::emit("flick", &row);
                }
            }
        }
        for kind in [0u32, 1, 2, 3, 4, 5, 6] {
            for release in [true, false] {
                for (n, h, x, z, w) in [
                    (4u64, 0u64, 10f32, 1f32, 100u32),
                    (4, 2, 50., 2., 200),
                    (1, 0, -0.0078125, 1., 16),
                    (1, 0, 16777216., 1., 16),
                    (1, 0, 1., f32::NAN, 16),
                    (2, 0, f32::INFINITY, 1., 1),
                    (0, 0, 2., 2., 16),
                    (6001, 0, 1., 1., 1),
                    (3, 0, f32::MAX, 1., 1),
                    (1, 0, 1., 1., u32::MAX),
                    (1, u64::MAX, 2., 1., 16),
                ] {
                    let mut s = new_session();
                    let a = [x, 10.];
                    let b = if kind == 6 { a } else if x==16777216. { [f32::from_bits(0x3bffffff), 50.] } else { [50., 50.] };
                    let size = [w, 100];
                    let p = Player(0);
                    let v = ViewId(0);
                    let r = match kind {
                        0..=3 => s.pointer(p, v, [PointerPhase::Down, PointerPhase::Move, PointerPhase::Up, PointerPhase::Cancel][kind as usize], x, 10., size, z),
                        4 => s.flick_leased(p, v, a, b, n, release, size, z, None),
                        5 => s.detent_drag_leased(p, v, a, b, n, h, release, size, z, None),
                        _ => s.longpress_leased(p, v, a, n, release, size, z, None),
                    };
                    let mut row = kind.to_le_bytes().to_vec();
                    for i in [x, 10., b[0], b[1], z] {
                        row.extend(i.to_le_bytes());
                    }
                    row.extend(w.to_le_bytes());
                    row.extend(n.to_le_bytes());
                    row.extend(h.to_le_bytes());
                    row.push(release as u8);
                    match r {
                        Ok(()) => {
                            row.push(0);
                            let d: RecordedDrive =
                                exact_game_data::decode(&s.export_drive_bytes().unwrap()).unwrap();
                            for i in d.inputs {
                                let exact_game_core::InputKind::Pointer(pt) = i.event.kind else {
                                    panic!()
                                };
                                for v in [
                                    i.event.at.0,
                                    match pt.phase {
                                        PointerPhase::Down => 0,
                                        PointerPhase::Move => 1,
                                        PointerPhase::Up => 2,
                                        _ => 3,
                                    },
                                    pt.position[0] as u32 as u64,
                                    pt.position[1] as u32 as u64,
                                    pt.view_size[0] as u64,
                                    pt.view_size[1] as u64,
                                ] {
                                    row.extend(v.to_le_bytes());
                                }
                            }
                        }
                        Err(PlaytestError::BudgetExceeded { requested, .. }) => {
                            row.push(1);
                            row.extend(requested.to_le_bytes());
                        }
                        Err(PlaytestError::NonFiniteInput(_)) => row.push(2),
                        Err(PlaytestError::InvalidScale(_)) => row.push(3),
                        Err(PlaytestError::InvalidCoordinate(s)) => {
                            row.push(if s.starts_with("pointer") { 4 } else { 5 })
                        }
                        Err(e) => panic!("{e}"),
                    }
                    super::emit("gesture", &row);
                }
            }
        }
    }
}
mod json;
mod selection;
mod clock {
    include!("adapter/clock.rs");
}
mod messages;
mod actionability {
    pub(crate) use super::original::group_owner_actionability;
}
mod render {
    include!("adapter/render.rs");
}
mod pixel;

fn round_vectors() {
    for x in [
        0.0_f64, -0.0, 0.49, -0.49, 0.5, -0.5, 1.5, -1.5, 2.5, -2.5,
        0.5_f64.next_down(), 0.5_f64.next_up(), 1.5_f64.next_down(), 1.5_f64.next_up(),
        2147483647.5, -2147483648.5, 4294967295.5, 4503599627370495.5,
        4503599627370496.0, f64::from_bits(1), f64::MAX, f64::INFINITY, f64::NEG_INFINITY,
    ] {
        let x = std::hint::black_box(x);
        let mut row = x.to_le_bytes().to_vec();
        row.extend(libm::round(x).to_le_bytes());
        row.extend(x.round().to_le_bytes());
        emit("round", &row);
    }
}

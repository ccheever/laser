use exact_android_shell::{Input, KeySample, PadAxisSample, PadButtonSample, Phase, PointerSample};
use exact_game_android::*;
use exact_game_host::{HostTime, WallTime};
use std::io::Write;

pub fn answers() {
    let mut dst = std::fs::File::create("input.bin").unwrap();
    let mut a = AndroidInputAdapter::new(1.0);
    let mut clock = 0u64;
    let mut apply = |op: u8, id: i32, index: u8, x: f32, y: f32| {
        clock += 1;
        let time = clock;
        let wall = clock + 1000;
        let on = index != 0;
        let mut drained = Vec::new();
        match op {
            0 => a.on_shell_input(Input::Focus {
                focused: on,
                at_ns: time,
                wall_ns: wall,
            }),
            1 => a.set_resumed(on, HostTime(time), WallTime(wall)),
            2 => a.set_window_focused(on, HostTime(time), WallTime(wall)),
            3 => a.forget_world_focus(),
            4 => drained = a.drain(),
            5 => a.on_shell_input(Input::PadButton(PadButtonSample {
                device: id,
                button: index,
                down: x != 0.0,
                at_ns: time,
            })),
            6 => a.on_shell_input(Input::PadAxis(PadAxisSample {
                device: id,
                axis: index,
                value: x,
                at_ns: time,
            })),
            7 => a.on_shell_input(Input::PadRemoved {
                device: id,
                at_ns: time,
            }),
            8 => a.on_shell_input(Input::Key(KeySample {
                device: id,
                scan_code: 0,
                code: 29,
                phase: if on { Phase::Down } else { Phase::Up },
                at_ns: time,
                repeat_count: 0,
            })),
            9 => a.set_density(x),
            10..=16 => {
                if op == 16 {
                    a.on_shell_input(Input::Pointer(PointerSample {
                        id,
                        phase: Phase::Cancel,
                        x_px: x,
                        y_px: y,
                        at_ns: time,
                        primary: false,
                        density: 1.0,
                    }));
                } else {
                    let action = [
                        AndroidMotionAction::Down,
                        AndroidMotionAction::Move,
                        AndroidMotionAction::Up,
                        AndroidMotionAction::Cancel,
                        AndroidMotionAction::PointerDown {
                            action_index: index as usize,
                        },
                        AndroidMotionAction::PointerUp {
                            action_index: index as usize,
                        },
                    ][(op - 10) as usize];
                    let sample = AndroidMotionSample {
                        pointer_id: id,
                        x_px: x,
                        y_px: y,
                        timestamp_ns: time + 10,
                    };
                    a.on_touch_batch(&AndroidTouchBatch {
                        action,
                        timestamp_ns: time,
                        current: if index == 255 { vec![] } else { vec![sample] },
                        history: vec![],
                    });
                }
            }
            _ => unreachable!(),
        }
        let mut write = |prefix: [u8; 8], id: i32, time: u64, x: u32, y: u32, wall: u64| {
            dst.write_all(&prefix).unwrap();
            dst.write_all(&id.to_le_bytes()).unwrap();
            dst.write_all(&time.to_le_bytes()).unwrap();
            dst.write_all(&x.to_le_bytes()).unwrap();
            dst.write_all(&y.to_le_bytes()).unwrap();
            dst.write_all(&wall.to_le_bytes()).unwrap();
        };
        write(
            [
                op,
                index,
                a.waiting() as u8,
                a.active_holds() as u8,
                a.active_pointer_id().unwrap_or(-1) as u8,
                a.dropped_downs as u8,
                a.derived_focused() as u8,
                drained.len() as u8,
            ],
            id,
            time,
            x.to_bits(),
            y.to_bits(),
            wall,
        );
        for event in drained {
            let mut line = |tag, index, device, time, x, y, wall| {
                write([tag, index, 0, 0, 0, 0, 0, 0], device, time, x, y, wall)
            };
            match event {
                AndroidEvent::Pointer { at, phase, points } => line(
                    phase as u8,
                    0,
                    0,
                    at.0,
                    points[0].to_bits(),
                    points[1].to_bits(),
                    0,
                ),
                AndroidEvent::Focus { at, wall, focused } => {
                    line(8, 0, 0, at.0, focused as u32, 0, wall.0)
                }
                AndroidEvent::Key { at, code, down } => {
                    assert_eq!(code, "KeyA");
                    line(4, 0, 0, at.0, down as u32, 0, 0)
                }
                AndroidEvent::PadRemoved { at, device } => line(7, 0, device, at.0, 0, 0, 0),
                AndroidEvent::PadAxis {
                    at,
                    device,
                    axis,
                    value,
                } => line(6, axis as u8, device, at.0, value.to_bits(), 0, 0),
                AndroidEvent::PadButton {
                    at,
                    device,
                    button,
                    down,
                } => line(5, button as u8, device, at.0, down as u32, 0, 0),
            }
        }
    };
    for (op, id, index) in [
        (8, 1, 1),
        (3, 0, 0),
        (1, 0, 1),
        (2, 0, 1),
        (8, 1, 1),
        (8, 1, 1),
        (8, 2, 1),
        (8, 1, 0),
        (8, 2, 0),
        (4, 0, 0),
    ] {
        apply(op, id, index, 0., 0.);
    }
    for density in [2., 0., -1., f32::INFINITY, 1.] {
        apply(9, 0, 0, density, 0.);
        for (op, id, i, x) in [
            (10, -1, 0, 0.),
            (10, 32, 0, 0.),
            (10, 31, 0, 100.),
            (14, 2, 0, 120.),
            (11, 31, 0, 105.),
            (11, 31, 0, 120.),
            (11, 31, 0, 110.),
            (11, 31, 0, 100.),
            (11, 31, 0, f32::INFINITY),
            (15, 31, 1, 10.),
            (15, 2, 0, 10.),
            (15, 31, 0, 10.),
            (10, 3, 0, 1.),
            (10, 0, 0, 2.),
            (13, 0, 255, 1.),
            (10, 0, 0, 10.),
            (10, 0, 255, 0.),
            (10, 3, 0, f32::NAN),
            (10, 3, 0, 5.),
            (12, 3, 0, f32::NAN),
            (4, 0, 0, 0.),
        ] {
            apply(op, id, i, x, 4.);
        }
    }
    for i in 0..70 {
        apply(0, 0, i % 2, 0., 0.);
    }
    apply(4, 0, 0, 0., 0.);
    apply(4, 0, 0, 0., 0.);
    for _ in 0..2 {
        apply(10, 3, 0, 100., 4.);
        apply(11, 3, 0, 110., 4.);
        for _ in 0..30 {
            apply(8, 1, 1, 0., 0.);
            apply(8, 1, 0, 0., 0.);
        }
        apply(11, 3, 0, 120., 4.);
        apply(11, 3, 0, 105., 4.);
        apply(8, 1, 1, 0., 0.);
        apply(4, 0, 0, 0., 0.);
        apply(12, 3, 0, 0., 0.);
        apply(4, 0, 0, 0., 0.);
    }
    for (op, id, index) in [
        (5, 7, 16),
        (5, 7, 17),
        (5, -1, 0),
        (6, 2, 5),
        (6, 2, 6),
        (6, 1, 0),
        (7, 2, 0),
        (7, 2, 0),
        (0, 0, 0),
        (0, 0, 1),
        (4, 0, 0),
    ] {
        apply(op, id, index, 1., 0.);
    }
    let mut seed = 1234;
    for _ in 0..280 {
        let r = super::random(&mut seed);
        let op = ((r >> 16) % 17) as u8;
        let id = ((r >> 8) % 3) as i32;
        apply(op, id, (r % 2) as u8, ((r >> 3) % 13) as f32, 10.);
    }
    apply(4, 0, 0, 0., 0.);
}

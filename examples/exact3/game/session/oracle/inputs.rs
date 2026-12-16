// The private held module runs unchanged against the same core event type.
// The event constructor and scripts come from tests/admit.rs.
use exact_game_session::core::{InputEvent, InputKind, Player, Pointer, PointerPhase, Tick};
use exact_game_session::Session;
use std::io::Write;
mod advance;
mod devices;
mod examples;
mod held;
mod policies;
mod readers;
mod reload;
include!("settings.rs");
include!("scripts.rs");
include!("contact.rs");
fn sample(x: i32, y: i32, view: u32, player: u8) -> InputEvent {
    let mut e = pointer(0, view, Move, x);
    e.player = Player(player);
    if let InputKind::Pointer(p) = &mut e.kind {
        p.position[1] = y;
    }
    e
}
fn pos([x, y]: [i32; 2]) -> u64 {
    (x as u32 as u64) | ((y as u32 as u64) << 32)
}
fn project(e: &InputEvent) -> [u64; 2] {
    let (_, p) = e.kind.pointer_sample().unwrap();
    [p.view as u64 | ((e.player.0 as u64) << 32), pos(p.position)]
}
fn movement(
    w: &mut impl Write,
    events: &mut Vec<InputEvent>,
    event: InputEvent,
    anchor: Option<[i32; 2]>,
    latest: bool,
) {
    let old = events.clone();
    let [key, p] = project(&event);
    held::hold(events, event, anchor, latest);
    let i = events.iter().rposition(|e| project(e) == [key, p]).unwrap();
    let retired = 1 + old.len() - events.len();
    assert_eq!(old[..i], events[..i]);
    assert_eq!(old[i + retired..], events[i + 1..]);
    write!(
        w,
        "hold {key} {p} {} {} {} {}",
        anchor.map_or(0, pos),
        anchor.is_some() as u32,
        latest as u32,
        i as u64 | ((retired as u64) << 32)
    )
    .unwrap();
    for v in old.iter().flat_map(project) {
        write!(w, " {v}").unwrap();
    }
    writeln!(w).unwrap();
}
fn take(w: &mut impl Write, events: &mut Vec<InputEvent>, i: usize) {
    let old = events.clone();
    let (first, last) = held::take(events, i);
    assert_eq!(first, old[i]);
    if let Some(other) = &last {
        assert_eq!(*other, old[i + 1]);
    }
    assert_eq!(old[..i], events[..i]);
    assert_eq!(old[i + 1 + last.is_some() as usize..], events[i..]);
    write!(w, "take {i} {}", 1 + last.is_some() as usize).unwrap();
    for v in old.iter().flat_map(project) {
        write!(w, " {v}").unwrap();
    }
    writeln!(w).unwrap();
}
#[test]
fn vectors() {
    let mut w = std::fs::File::create(std::env::var("ROWS").unwrap()).unwrap();
    for (_, turns, _) in scripts() {
        let mut events = vec![];
        let mut anchors = std::collections::BTreeMap::new();
        let mut paused = false;
        for (inputs, pause, n) in turns {
            for (view, phase, x) in inputs {
                if phase == Move {
                    movement(
                        &mut w,
                        &mut events,
                        pointer(0, view, Move, x),
                        anchors.get(&view).copied(),
                        false,
                    );
                } else {
                    if let Some(i) = events.iter().position(|e| project(e)[0] == view as u64) {
                        take(&mut w, &mut events, i);
                    }
                    if phase == Down {
                        anchors.insert(view, [x, 0]);
                    } else {
                        anchors.remove(&view);
                    }
                }
            }
            paused = pause.unwrap_or(paused);
            if n > 0 && !paused {
                while !events.is_empty() {
                    take(&mut w, &mut events, 0);
                }
            }
        }
    }
    for latest in [false, true] {
        let mut events = vec![];
        for (x, y, v, p) in [
            (i32::MIN, i32::MIN, 1, 2),
            (100, 2, 1, 1),
            (1, 1, 1, 2),
            (0, 5, 1, 2),
            (i32::MIN, i32::MIN, 1, 2),
            (9, 3, 1, 2),
        ] {
            movement(
                &mut w,
                &mut events,
                sample(x, y, v, p),
                Some([i32::MAX; 2]),
                latest,
            );
        }
        take(&mut w, &mut events, 0);
        take(&mut w, &mut events, 0);
    }
    let mut a = vec![];
    for x in [9, 2, 8, -9, 1, -11] {
        movement(&mut w, &mut a, sample(x, 0, 0, 0), Some([0, 0]), false);
    }
    // A single square is nearly 2^64. The added y square crosses 2^64
    // but yields a smaller low limb. Check both directions at nonzero index.
    let h = i32::MAX;
    for pair in [[h, h - 100_000], [h - 100_000, h]] {
        let mut held = vec![sample(0, 0, 1, 0)];
        for y in pair {
            movement(
                &mut w,
                &mut held,
                sample(i32::MIN, y, 2, 0),
                Some([h, h]),
                false,
            );
        }
        held.push(sample(3, 5, 3, 0));
        take(&mut w, &mut held, 1);
    }
    settings(&mut w);
    restoration::cases(&mut w);
    readers::capture(&mut w);
    advance::record(&mut w);
    devices::record(&mut w);
    policies::record(&mut w);
    examples::record(&mut w);
    let s = Session::new(1, 1);
    for p in [
        0.,
        -0.,
        -1.,
        0.125,
        0.5,
        1.,
        1.25,
        2.5,
        4096.,
        8192.,
        8192.5,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        f32::MAX,
        f32::from_bits(1),
        f32::from_bits(0x8000_0001),
    ] {
        for scale in [0.5, 1., 2., f32::NAN, -0., 0., f32::INFINITY, f32::NEG_INFINITY, f32::from_bits(1)] {
            for [x, y] in [[p, 1.], [1., p], [p, p]] {
                let result = s
                    .pixels([x, y], scale)
                    .map_or(0, |[a, b]| a as u64 | ((b as u64) << 32));
                writeln!(
                    w,
                    "pixels {} {} {} {result}",
                    x.to_bits(),
                    y.to_bits(),
                    scale.to_bits()
                )
                .unwrap();
            }
        }
    }
}
pub use exact_game_core as core;

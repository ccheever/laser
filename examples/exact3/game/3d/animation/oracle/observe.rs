#![allow(dead_code)]
mod bytes;
mod clocks;
mod stage;
use exact_game_asset::skeleton::Matrix;
use exact_game_clips::FrameClips;
use exact_game_core::Tick;

thread_local! {static EXPECTED: std::cell::RefCell<Vec<u8>>=const {std::cell::RefCell::new(Vec::new())};}
fn put(x: u32) {
    EXPECTED.with(|dst| dst.borrow_mut().extend(x.to_le_bytes()));
}

// Record only observations of the original ClockPair with real clip rows.
// Zero, one and two are local identities for previous, current and absence.
fn observe(pair: &clocks::ClockPair, previous: FrameClips, current: FrameClips) {
    let different = previous != current;
    let tick = pair.tick.0;
    let last = previous.moving();
    let now = current.moving();
    put(u32::from(different) | u32::from(last) << 1 | u32::from(now) << 2);
    put(tick as u32);
    let id = |v| u32::from(v != previous);
    let flags = |c: &clocks::ClockPair| u32::from(c.active()) | u32::from(c.moving()) << 1;
    let mut next = *pair;
    assert!(!next.turn(Tick(tick)));
    let changed = next.turn(Tick(tick + 1));
    put(flags(pair) | u32::from(changed) << 2);
    put(flags(&next));
    for phase in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let (row, fraction, side) = pair.at(phase);
        assert_eq!(pair.states()[side], row);
        put(id(row) | (side as u32) << 1);
        put(fraction.to_bits());
        put(pair.phase_key(phase));
    }
    for (offset, restart) in [(0, false), (1, false), (2, false), (2, true)] {
        let mut p = *pair;
        let time = Tick(tick - 1 + offset);
        p.set(previous, time, restart);
        let [a, b] = p.states();
        put(id(a) | id(b) << 1 | u32::from(p.previous.is_some()) << 2 | flags(&p) << 3);
    }
}
mod text;
mod draw;
mod slots;
mod rig;
mod pose;
fn main() {
    let list=exact_game_3d::animation_list();
    assert_eq!(list.looks.len(),1);
    std::fs::write("listing.bin",[list.id.0.to_le_bytes(),list.looks[0].id.to_le_bytes()].concat()).unwrap();
    slots::run();
    pose::run();
    stage::harvest();
    clocks::tests::every_mode_fade_and_blend_has_the_current_ticks_exact_endpoint();
    clocks::tests::a_replaced_clip_and_a_started_fade_keep_the_previous_interval();
    EXPECTED.with(|dst| std::fs::write("clock.bin", &*dst.borrow()).unwrap());
    let mut rng = 98123u32;
    let rows: Vec<_> = (0..13)
        .map(|_| {
            Matrix(std::array::from_fn(|_| {
                std::array::from_fn(|_| {
                    rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                    f32::from_bits(rng)
                })
            }))
        })
        .collect();
    let mut dst = Vec::new();
    for len in [0, 1, 47, 48, 49, 95, 96, 97, 576, 623, 624, 625, 672] {
        let mut b = vec![0xa5; len];
        bytes::encode_into(rows.iter(), &mut b);
        dst.extend((len as u32).to_le_bytes());
        dst.extend(b);
    }
    std::fs::write("palette.bin", dst).unwrap();
}

use crate::ffi::{gs_hold, gs_take_moves};
use exact_game_core::InputEvent;
fn pack([x, y]: [i32; 2]) -> u64 {
    (x as u32 as u64) | ((y as u32 as u64) << 32)
}
fn project(e: &InputEvent) -> [u64; 2] {
    let (slot, p) = e
        .kind
        .pointer_sample()
        .expect("held moves belong to pointers");
    [
        p.view as u64 | ((e.player.0 as u64) << 32) | (slot.map_or(0, |s| s as u64 + 1) << 40),
        pack(p.position),
    ]
}
fn loan<T>(events: &[InputEvent], f: impl FnOnce(&[u64]) -> T) -> T {
    let mut small = [0; 32];
    let mut large;
    let n = events.len() * 2;
    let rows = if n <= small.len() {
        &mut small[..n]
    } else {
        large = vec![0; n];
        &mut large[..]
    };
    for (pair, e) in rows.chunks_exact_mut(2).zip(events) {
        pair.copy_from_slice(&project(e));
    }
    f(rows)
}
pub(crate) fn hold(
    moves: &mut Vec<InputEvent>,
    event: InputEvent,
    anchor: Option<[i32; 2]>,
    latest_only: bool,
) {
    let [key, pos] = project(&event);
    let plan = loan(moves, |rows| {
        gs_hold(
            rows,
            key,
            pos,
            anchor.map_or(0, pack),
            anchor.is_some() as u32,
            latest_only as u32,
        )
        .unwrap()
    });
    let i = plan as u32 as usize;
    moves.splice(i..i + (plan >> 32) as usize, [event]);
}
pub(crate) fn take(moves: &mut Vec<InputEvent>, at: usize) -> (InputEvent, Option<InputEvent>) {
    let n = loan(moves, |rows| {
        gs_take_moves(rows, at.try_into().unwrap()).unwrap()
    });
    let mut drain = moves.drain(at..at + n as usize);
    (drain.next().unwrap(), drain.next())
}

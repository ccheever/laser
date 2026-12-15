use crate::ffi::{gs_release_move, gs_store_move};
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
// The tokens are input positions and, on insertion, one final token for
// the new event. Marshal the prefix back into Sim and hand the suffix to Tape.
fn publish(
    moves: &mut Vec<InputEvent>,
    incoming: Option<InputEvent>,
    take: bool,
    run: impl FnOnce(&[u64], &mut [u32]) -> u32,
) -> [Option<InputEvent>; 2] {
    const SMALL: usize = 17;
    let n = moves.len() + usize::from(incoming.is_some());
    let mut ids = [0; SMALL];
    let mut payload: [Option<InputEvent>; SMALL] = std::array::from_fn(|_| None);
    let mut extra_ids;
    let mut extra_payload;
    let (order, objects) = if n <= SMALL {
        (&mut ids[..n], &mut payload[..n])
    } else {
        extra_ids = vec![0; n];
        extra_payload = vec![None; n];
        (&mut extra_ids[..], &mut extra_payload[..])
    };
    let count = loan(moves, |rows| run(rows, order)) as usize;
    assert!(count <= n);
    for (slot, object) in objects.iter_mut().zip(moves.drain(..).chain(incoming)) {
        *slot = Some(object);
    }
    let mut get = |&id: &u32| objects[id as usize].take().expect("live event token");
    moves.extend(order[..count].iter().map(&mut get));
    let mut result = [None, None];
    if take {
        for (dst, item) in result.iter_mut().zip(order[count..].iter().map(get)) {
            *dst = Some(item);
        }
    }
    result
}
pub(crate) fn hold(
    moves: &mut Vec<InputEvent>,
    event: InputEvent,
    anchor: Option<[i32; 2]>,
    latest_only: bool,
) {
    let [key, pos] = project(&event);
    publish(moves, Some(event), false, |rows, order| {
        gs_store_move(
            rows,
            key,
            pos,
            anchor.map_or(0, pack),
            anchor.is_some() as u32,
            latest_only as u32,
            order,
        )
        .unwrap()
    });
}
pub(crate) fn take(moves: &mut Vec<InputEvent>, at: usize) -> (InputEvent, Option<InputEvent>) {
    let [first, last] = publish(moves, None, true, |rows, order| {
        gs_release_move(rows, at.try_into().unwrap(), order).unwrap()
    });
    (first.unwrap(), last)
}

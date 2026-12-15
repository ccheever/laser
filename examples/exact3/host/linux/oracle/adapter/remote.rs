use crate::{k, Rect};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

pub fn nearest(
    d: Direction,
    from: Rect,
    candidates: impl IntoIterator<Item = (u32, Rect)>,
) -> Option<u32> {
    let stops: Vec<_> = candidates
        .into_iter()
        .flat_map(|(id, r)| [id as i32, r.x, r.y, r.w, r.h])
        .collect();
    let v = k::lx_nearest(d as u32, from.x, from.y, from.w, from.h, &stops).unwrap();
    assert!(v >> 32 <= 1);
    (v != 0).then_some(v as u32)
}

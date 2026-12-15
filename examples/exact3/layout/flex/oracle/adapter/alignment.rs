use exact_layout::*;
use flex_k as k;

#[derive(Clone, Copy)]
pub(crate) struct Packing(u32);

impl Packing {
    pub fn justify(j: JustifyContent, reverse: bool) -> Self {
        Self(k::fx_justify(j as u32, reverse).unwrap())
    }
    pub fn lines(a: AlignContent, reverse: bool) -> Self {
        Self(k::fx_lines(a as u32, reverse).unwrap())
    }
    pub fn before(self, index: usize, count: usize, free: i64) -> i64 {
        k::fx_before(
            self.0,
            index.try_into().unwrap(),
            count.try_into().unwrap(),
            free,
        )
        .unwrap()
    }
    pub fn static_alignment(self, flex_reverse: bool, reverse: bool) -> StaticAlignment {
        use StaticAlignment::*;
        match k::fx_static_alignment(self.0, flex_reverse, reverse).unwrap() {
            0 => Near,
            1 => Far,
            7 => SpaceCenter,
            8 => SpaceEnd,
            _ => unreachable!("invalid alignment"),
        }
    }
}

pub(crate) fn share_prefix(free: i64, index: usize, count: usize, reverse: bool) -> i64 {
    k::fx_share_prefix(
        free,
        index.try_into().unwrap(),
        count.try_into().unwrap(),
        reverse,
    )
    .unwrap()
}
pub(crate) fn cross_packing(a: AlignItems, reverse: bool) -> Packing {
    Packing(k::fx_cross_packing(a as u32, reverse).unwrap())
}
pub(crate) fn cross_offset(a: AlignItems, reverse: bool, free: i64) -> i64 {
    k::fx_cross_offset(a as u32, reverse, free).unwrap()
}

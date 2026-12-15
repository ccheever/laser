use crate::alignment::Packing;
use exact_layout::{AlignContent, AlignItems, JustifyContent};

pub fn tag(p: Packing) -> u64 {
    match p {
        Packing::Start => 0,
        Packing::End => 1,
        Packing::Center(r) => 2 + 8 * r as u64,
        Packing::Between(r) => 3 + 8 * r as u64,
        Packing::Around(r) => 4 + 8 * r as u64,
        Packing::Evenly(r) => 5 + 8 * r as u64,
    }
}

pub fn packing(v: u64) -> Packing {
    let r = v & 8 != 0;
    match v & 7 {
        0 => Packing::Start,
        1 => Packing::End,
        2 => Packing::Center(r),
        3 => Packing::Between(r),
        4 => Packing::Around(r),
        5 => Packing::Evenly(r),
        _ => unreachable!(),
    }
}

pub fn justify(k: usize) -> JustifyContent {
    use JustifyContent::*;
    [
        Normal,
        FlexStart,
        FlexEnd,
        Start,
        End,
        Center,
        SpaceBetween,
        SpaceAround,
        SpaceEvenly,
        Stretch,
    ][k]
}
pub fn lines(k: usize) -> AlignContent {
    use AlignContent::*;
    [
        Normal,
        Stretch,
        Start,
        End,
        FlexStart,
        FlexEnd,
        Center,
        SpaceBetween,
        SpaceAround,
        SpaceEvenly,
        Baseline,
        LastBaseline,
    ][k]
}
pub fn cross(k: usize) -> AlignItems {
    use AlignItems::*;
    [
        Normal,
        Stretch,
        Start,
        End,
        FlexStart,
        FlexEnd,
        Center,
        Baseline,
        LastBaseline,
    ][k]
}

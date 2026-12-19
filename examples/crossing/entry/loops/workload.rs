//! @ref LLP 0049.017.012.002#consecutive-ranges-in-one-entry
use super::*;

pub(super) fn edit(x: &mut [u32]) -> Edit {
    Edit {
        ptr: x.as_mut_ptr(),
        len: x.len().try_into().unwrap(),
    }
}
pub(super) fn view(x: &[u32]) -> View {
    View {
        ptr: x.as_ptr(),
        len: x.len().try_into().unwrap(),
    }
}

pub(super) fn advance(cells: &mut [u32], fuse: bool) -> (u32, u32) {
    let (mut speed, mut pos, mut sum) = (0u32, 0u32, 0u32);
    for (i, v) in cells.iter_mut().enumerate() {
        speed = speed.wrapping_add(*v);
        pos = pos.wrapping_add(speed);
        *v = pos;
        if fuse && pos != 0 {
            sum = sum.wrapping_add(pos ^ i as u32)
        }
    }
    (pos, pos.wrapping_add(sum))
}

pub(super) fn input(n: usize, pct: usize, seed: u32) -> Vec<u32> {
    // Second differences give controlled zero density after integration.
    let (mut last, mut delta, mut x) = (0u32, 0u32, seed);
    (0..n)
        .map(|_| {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            let p = if x as usize % 100 < pct { x | 1 } else { 0 };
            let d = p.wrapping_sub(last);
            let z = d.wrapping_sub(delta);
            last = p;
            delta = d;
            z
        })
        .collect()
}

pub(super) fn val(a: &[u32]) -> Val {
    Val::Slice(a.iter().map(|&x| Val::Int(x.into())).collect())
}
pub(super) fn shuffle<T>(items: &mut [T], seed: &mut u32) {
    for i in (1..items.len()).rev() {
        *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        items.swap(i, ((*seed as u64 * (i + 1) as u64) >> 32) as usize);
    }
}

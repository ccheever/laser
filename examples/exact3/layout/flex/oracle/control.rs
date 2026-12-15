// Integrated timings only. Use the same adapter and record layout as K.
// These Rust bodies never enter the differential or integration gate.
#![allow(dead_code)]
mod alignment;
mod compact;
mod packing;
mod quotient;
mod stock;
use alignment::Packing;
use flex_k as k;
pub use k::{FxResolution, FxShares, FxTarget};
type Checked<T> = Result<T, ()>;

#[inline(never)]
pub fn fx_share_prefix(f: i64, i: u32, n: u32, r: bool) -> Checked<i64> {
    Ok(quotient::matched(f, i, n, r))
}
#[inline(never)]
pub fn fx_justify(a: u32, r: bool) -> Checked<u32> {
    Ok(packing::tag(Packing::justify(packing::justify(a as usize), r)) as u32)
}
#[inline(never)]
pub fn fx_lines(a: u32, r: bool) -> Checked<u32> {
    Ok(packing::tag(Packing::lines(packing::lines(a as usize), r)) as u32)
}
#[inline(never)]
pub fn fx_cross_packing(a: u32, r: bool) -> Checked<u32> {
    Ok(packing::tag(alignment::cross_packing(packing::cross(a as usize), r)) as u32)
}
#[inline(never)]
pub fn fx_static_alignment(p: u32, flex: bool, r: bool) -> Checked<u32> {
    Ok(packing::packing(u64::from(p)).static_alignment(flex, r) as u32)
}
#[inline(never)]
pub fn fx_before(p: u32, i: u32, n: u32, f: i64) -> Checked<i64> {
    Ok(quotient::matched_before(p, i, n, f))
}
#[inline(never)]
pub fn fx_cross_offset(a: u32, r: bool, f: i64) -> Checked<i64> {
    Ok(quotient::matched_before(fx_cross_packing(a, r)?, 0, 1, f))
}
#[inline(never)]
pub fn fx_factor(v: f32) -> Checked<f64> {
    Ok(stock::factor(v))
}
#[inline(never)]
pub fn fx_target(base: i32, low: i32, high: i32, grow: u32, shrink: u32) -> Checked<FxTarget> {
    Ok(FxTarget {
        base,
        low,
        high,
        grow,
        shrink,
        size: base,
        ..Default::default()
    })
}
#[inline(never)]
pub fn fx_hypothetical(t: &FxTarget) -> Checked<i32> {
    Ok(t.base.min(t.high).max(t.low).max(0))
}
#[inline(never)]
pub fn fx_shares(remaining: i64) -> Checked<FxShares> {
    Ok(FxShares { remaining })
}
#[inline(never)]
pub fn fx_next(s: &mut FxShares, w: f64, t: f64) -> Checked<i64> {
    let v = if w == 0. {
        0
    } else {
        (s.remaining as f64 * (w / t)).round() as i64
    };
    s.remaining = s.remaining.checked_sub(v).ok_or(())?;
    Ok(v)
}
#[inline(never)]
pub fn fx_start(capacity: i64, growing: bool) -> Checked<FxResolution> {
    Ok(FxResolution {
        capacity,
        initial: capacity,
        growing: growing as u32,
        ..Default::default()
    })
}
#[inline(never)]
pub fn fx_boundary(s: &mut FxResolution, n: u32) -> Checked<u32> {
    if s.index != n || s.phase > 3 || s.growing > 1 || s.active > n {
        return Ok(0);
    }
    Ok(compact::boundary(s, n))
}
#[inline(never)]
pub fn fx_advance(s: &mut FxResolution, t: &mut FxTarget, n: u32) -> Checked<u32> {
    if s.index >= n
        || s.phase > 3
        || s.growing > 1
        || s.active > n
        || (s.phase == 1 && t.frozen == 0 && s.active >= n)
    {
        return Ok(0);
    }
    Ok(if compact::attempt(s, t, n).is_some() {
        1
    } else {
        3
    })
}

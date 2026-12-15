// Timing control only. The oracle uses the pin directly. Match the K
// layout, checked operations, one-credit offer and external call boundary.
use super::k::{FxProgress, FxResolution, FxTarget};
use super::stock::factor;

fn weight(t: &FxTarget, grow: bool) -> f64 {
    if grow {
        factor(f32::from_bits(t.grow))
    } else {
        factor(f32::from_bits(t.shrink)) * f64::from(t.base.max(0))
    }
}

pub fn attempt(s: &mut FxResolution, t: &mut FxTarget, n: u32) -> Option<()> {
    let grow = s.growing != 0;
    let base = i64::from(t.base);
    match s.phase {
        0 => {
            let h = t.base.min(t.high).max(t.low).max(0);
            let f = factor(f32::from_bits(if grow { t.grow } else { t.shrink }));
            let frozen = f == 0. || if grow { t.base > h } else { t.base < h };
            let size = if frozen { h } else { t.base };
            s.initial = s.initial.checked_sub(i64::from(size))?;
            t.size = size;
            t.frozen = frozen as u32;
        }
        1 if t.frozen == 0 => {
            s.free = s.free.checked_sub(base)?;
            s.active += 1;
            let f = factor(f32::from_bits(if grow { t.grow } else { t.shrink }));
            s.factors = (f64::from_bits(s.factors) + f).to_bits();
            s.weights = (f64::from_bits(s.weights) + weight(t, grow)).to_bits();
            t.through = s.weights;
        }
        1 => s.free = s.free.checked_sub(i64::from(t.size))?,
        2 if t.frozen == 0 => {
            let w = weight(t, grow);
            let share = if w == 0. {
                0
            } else {
                (s.remaining as f64 * (w / f64::from_bits(t.through))).round() as i64
            };
            let left = s.remaining.checked_sub(share)?;
            let raw = base.checked_add(share)?;
            let size = raw.min(t.high.into()).max(t.low.into()).max(0);
            let v = size.checked_sub(raw)?;
            s.violations = s.violations.checked_add(v)?;
            s.remaining = left;
            t.size = size as i32;
            t.sign = v.signum() as i32;
        }
        3 if t.frozen == 0 => t.frozen = (i64::from(t.sign) == s.violations.signum()) as u32,
        _ => (),
    }
    s.index = if s.phase == 2 {
        s.index.checked_sub(1).unwrap_or(n)
    } else {
        s.index + 1
    };
    Some(())
}

#[inline(never)]
pub fn offer(s: &mut FxResolution, rows: &mut [FxTarget], credit: u32, p: &mut FxProgress) -> u32 {
    let n = rows.len() as u32;
    p.paid = 0;
    if s.index > n || s.active > n || s.growing > 1 {
        return 0;
    }
    if s.phase == 4 && s.index == 0 {
        return 2;
    }
    if s.phase > 3 {
        return 0;
    }
    for _ in 0..credit {
        p.paid += 1;
        if s.index < n {
            let t = &mut rows[s.index as usize];
            if s.phase == 1 && t.frozen == 0 && s.active >= n {
                return 0;
            }
            if attempt(s, t, n).is_none() {
                return 3;
            }
            continue;
        }
        if boundary(s, n) == 2 {
            return 2;
        }
    }
    1
}

pub fn boundary(s: &mut FxResolution, n: u32) -> u32 {
    s.index = 0;
    match s.phase {
        1 if s.active == 0 => {
            s.phase = 4;
            return 2;
        }
        1 => {
            let f = f64::from_bits(s.factors);
            if f < 1. {
                let part = (s.initial as f64 * f) as i64;
                if part.wrapping_abs() < s.free.wrapping_abs() {
                    s.free = part;
                }
            }
            s.remaining = s.free;
            s.phase = 2;
            s.index = n - 1;
        }
        2 if s.violations == 0 => {
            s.phase = 4;
            return 2;
        }
        2 => s.phase = 3,
        _ => {
            s.phase = 1;
            s.weights = 0;
            s.free = s.capacity;
            s.factors = 0;
            s.violations = 0;
            s.active = 0;
        }
    }
    1
}

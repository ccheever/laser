// Compare only storage. All arms use the pin's own factor and PhaseShares
// for the reverse stack computation. Reuse one initialized allocation.
use super::{paired, stock};
use exact_layout_unit::{FlexItem, LayoutUnit as U};
use std::hint::black_box;
use std::mem::size_of;
mod table {
    include!(concat!(env!("TMPDIR"), "/borrow-targets/targets.rs"));
}
use table::*;

const N: usize = 32;
const REPEAT: usize = 4096;

fn size(shares: &mut stock::PhaseShares, base: i32, grow: f32, through: f64) -> i32 {
    let share = shares.next(stock::factor(grow), through);
    (i64::from(base) + share).clamp(0, i32::MAX.into()) as i32
}

#[inline(never)]
fn append(header: &mut FxTargetTable, rows: &mut [FxTarget], css: FlexItem, prefix: u64) {
    let i = header.used;
    assert!(i < rows.len() as u32);
    rows[i as usize] = FxTarget {
        base: css.base.raw(),
        size: css.base.raw(),
        low: css.min.raw(),
        high: css.max.raw(),
        grow: css.grow.to_bits(),
        shrink: css.shrink.to_bits(),
        through: prefix,
        ..Default::default()
    };
    header.used += 1;
}

#[inline(never)]
fn load(rows: &[FxTarget], i: u32) -> FxTarget {
    rows[i as usize]
}

#[inline(never)]
fn finish(rows: &mut [FxTarget], i: u32, result: i32) -> bool {
    rows[i as usize].size = result;
    i == 0
}

fn cycle(arm: usize, input: &[(FlexItem, f64)]) -> u64 {
    let mut sum = 0u64;
    if arm < 2 {
        let mut rows = Vec::with_capacity(N);
        for _ in 0..REPEAT {
            rows.clear();
            for &(css, through) in black_box(input) {
                let mut t = stock::Target::new(css);
                t.through = through;
                rows.push(t);
            }
            let mut shares = stock::PhaseShares::new(1021);
            for t in rows.iter_mut().rev() {
                t.size = U::from_raw(size(&mut shares, t.css.base.raw(), t.css.grow, t.through));
            }
            for t in black_box(&rows) {
                sum = sum.wrapping_mul(31).wrapping_add(t.size.raw() as u64);
            }
        }
    } else {
        let mut rows = vec![FxTarget::default(); N];
        for _ in 0..REPEAT {
            let mut h = if arm == 2 {
                FxTargetTable::default()
            } else {
                fx_targets_new().unwrap()
            };
            for &(css, through) in black_box(input) {
                if arm == 2 {
                    append(&mut h, &mut rows, css, through.to_bits());
                } else {
                    let n = fx_targets_need(h, rows.len() as u32, 1).unwrap();
                    rows.resize(n as usize, FxTarget::default());
                    fx_targets_append(
                        &mut h,
                        &mut rows,
                        css.base.raw(),
                        css.min.raw(),
                        css.max.raw(),
                        css.grow.to_bits(),
                        css.shrink.to_bits(),
                        through.to_bits(),
                    )
                    .unwrap();
                }
            }
            let live = &mut rows[..h.used as usize];
            let mut shares = stock::PhaseShares::new(1021);
            for i in (0..h.used).rev() {
                let t = if arm == 2 {
                    load(live, i)
                } else {
                    fx_targets_at(live, i).unwrap()
                };
                let result = size(
                    &mut shares,
                    t.base,
                    f32::from_bits(t.grow),
                    f64::from_bits(t.through),
                );
                let done = if arm == 2 {
                    finish(live, i, result)
                } else {
                    fx_targets_finish(live, i, result).unwrap()
                };
                assert_eq!(done, i == 0);
            }
            for t in black_box(live) {
                sum = sum.wrapping_mul(31).wrapping_add(t.size as u64);
            }
        }
    }
    sum
}

pub fn run() {
    let mut through = 0.0;
    let input: Vec<_> = (0..N)
        .map(|i| {
            let grow = (i % 7) as f32;
            through += stock::factor(grow);
            (
                FlexItem {
                    base: U::from_raw(i as i32 + 1),
                    min: U::ZERO,
                    max: U::from_raw(i32::MAX),
                    grow,
                    shrink: 0.0,
                },
                through,
            )
        })
        .collect();
    eprintln!(
        "Target bytes for 32 slots plus vector and header. Shipping {}. Matched and K {}.",
        size_of::<Vec<stock::Target>>() + N * size_of::<stock::Target>(),
        size_of::<(Vec<FxTarget>, FxTargetTable)>() + N * size_of::<FxTarget>()
    );
    paired("target_stack", |arm| cycle(arm, &input));
}

// Test-only proxy. Every answer comes from the unmodified package linked as r.
use r::LayoutUnit as Unit;
pub use r::{DistributionRule, Rounding, UnitDiagnostic, CONVERSION_TABLE, SCALE};
use std::{fs::OpenOptions, io::Write, sync::Mutex};
static LOG: Mutex<Option<std::fs::File>> = Mutex::new(None);
fn record(op: u8, words: &[u64]) {
    let mut guard = LOG.lock().unwrap();
    let f = guard.get_or_insert_with(|| {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(std::env::var("VECTORS").unwrap())
            .unwrap()
    });
    let mut row = vec![op];
    row.extend((words.len() as u32).to_le_bytes());
    for x in words {
        row.extend(x.to_le_bytes());
    }
    f.write_all(&row).unwrap();
}
fn diag(d: UnitDiagnostic) -> u64 {
    use UnitDiagnostic::*;
    match d {
        NanInput => 1,
        Saturated => 2,
        ZeroDenominator => 3,
        FactorClamped => 4,
        NeedsIntrinsicSize => 7,
    }
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct LayoutUnit(Unit);
type Checked = Result<LayoutUnit, UnitDiagnostic>;
fn conversion(op: u8, a: u64, b: u64, m: Rounding, y: Result<Unit, UnitDiagnostic>) -> Checked {
    record(
        op,
        &[
            a,
            b,
            m as _,
            y.map_or(0, |u| u.raw() as u64),
            y.err().map_or(0, diag),
        ],
    );
    y.map(LayoutUnit)
}
impl LayoutUnit {
    pub const MIN: Self = Self(Unit::MIN);
    pub const MAX: Self = Self(Unit::MAX);
    pub const ZERO: Self = Self(Unit::ZERO);
    pub fn from_raw(x: i32) -> Self {
        let y = Unit::from_raw(x);
        record(1, &[x as _, y.raw() as _]);
        Self(y)
    }
    pub fn raw(self) -> i32 {
        let y = self.0.raw();
        record(2, &[y as _, y as _]);
        y
    }
    pub fn from_f32(x: f32, m: Rounding) -> Checked {
        conversion(3, x.to_bits() as _, 0, m, Unit::from_f32(x, m))
    }
    pub fn from_f64(x: f64, m: Rounding) -> Checked {
        conversion(4, x.to_bits(), 0, m, Unit::from_f64(x, m))
    }
    pub fn saturating_from_f64(x: f64, m: Rounding) -> Checked {
        conversion(5, x.to_bits(), 0, m, Unit::saturating_from_f64(x, m))
    }
    pub fn to_f64(self) -> f64 {
        let v = self.0.to_f64();
        record(6, &[self.0.raw() as _, v.to_bits()]);
        v
    }
}
impl std::ops::Add for LayoutUnit {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        let v = self.0 + b.0;
        record(7, &[self.0.raw() as _, b.0.raw() as _, v.raw() as _]);
        Self(v)
    }
}
impl std::ops::Sub for LayoutUnit {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        let v = self.0 - b.0;
        record(8, &[self.0.raw() as _, b.0.raw() as _, v.raw() as _]);
        Self(v)
    }
}
#[derive(Clone, Copy)]
pub struct LayoutSum(r::LayoutSum);
impl LayoutSum {
    pub const ZERO: Self = Self(r::LayoutSum::ZERO);
    pub fn raw(self) -> i64 {
        let v = self.0.raw();
        record(9, &[v as _, v as _]);
        v
    }
    pub fn add_unit(self, b: LayoutUnit) -> Self {
        let v = self.0.add_unit(b.0);
        record(10, &[self.0.raw() as _, b.0.raw() as _, v.raw() as _]);
        Self(v)
    }
    pub fn sub_unit(self, b: LayoutUnit) -> Self {
        let v = self.0.sub_unit(b.0);
        record(11, &[self.0.raw() as _, b.0.raw() as _, v.raw() as _]);
        Self(v)
    }
    pub fn saturate_to_unit(self) -> LayoutUnit {
        let v = self.0.saturate_to_unit();
        record(12, &[self.0.raw() as _, v.raw() as _]);
        LayoutUnit(v)
    }
}
#[derive(Clone, Copy)]
pub struct LayoutPos(r::LayoutPos);
impl LayoutPos {
    pub fn from_raw(x: i64) -> Self {
        let p = r::LayoutPos::from_raw(x);
        record(13, &[x as _, p.raw() as _]);
        Self(p)
    }
}
pub fn snap_edge(p: LayoutPos, n: i64, d: i64) -> i64 {
    let y = r::snap_edge(p.0, n, d);
    record(14, &[p.0.raw() as _, n as _, d as _, y as _]);
    y
}
pub fn snap_span(p: LayoutPos, x: LayoutUnit, n: i64, d: i64) -> (i64, i64) {
    let y = r::snap_span(p.0, x.0, n, d);
    record(
        15,
        &[
            p.0.raw() as _,
            x.0.raw() as _,
            n as _,
            d as _,
            y.0 as _,
            y.1 as _,
        ],
    );
    y
}
pub fn mul_div(x: LayoutUnit, n: i64, d: i64, m: Rounding) -> (LayoutUnit, Option<UnitDiagnostic>) {
    let (v, e) = r::mul_div(x.0, n, d, m);
    record(
        16,
        &[
            x.0.raw() as _,
            n as _,
            d as _,
            m as _,
            v.raw() as _,
            e.map_or(0, diag),
        ],
    );
    (LayoutUnit(v), e)
}
pub fn resolve_percent(x: LayoutUnit, p: f32, m: Rounding) -> Checked {
    conversion(
        17,
        x.0.raw() as _,
        p.to_bits() as _,
        m,
        r::resolve_percent(x.0, p, m),
    )
}
pub fn eval_calc_f64(x: f64, m: Rounding) -> Checked {
    conversion(18, x.to_bits(), 0, m, r::eval_calc_f64(x, m))
}
#[derive(Clone, Copy)]
pub struct FlexItem {
    pub base: LayoutUnit,
    pub min: LayoutUnit,
    pub max: LayoutUnit,
    pub grow: f32,
    pub shrink: f32,
}
type Parts = (Vec<LayoutUnit>, Option<UnitDiagnostic>);
pub fn distribute_phase(x: LayoutUnit, f: &[f32], m: DistributionRule) -> Parts {
    let (v, e) = r::distribute_phase(x.0, f, m);
    let mut row = vec![x.0.raw() as _, m as _, v.len() as u64, e.map_or(0, diag)];
    assert_eq!(v.len(), f.len());
    for (a, b) in f.iter().zip(&v) {
        row.extend([a.to_bits() as u64, b.raw() as _]);
    }
    record(19, &row);
    (v.into_iter().map(LayoutUnit).collect(), e)
}
pub fn resolve_flexible_lengths(x: LayoutUnit, f: &[FlexItem], m: DistributionRule) -> Parts {
    let rows = f
        .iter()
        .map(|i| r::FlexItem {
            base: i.base.0,
            min: i.min.0,
            max: i.max.0,
            grow: i.grow,
            shrink: i.shrink,
        })
        .collect::<Vec<_>>();
    let (v, e) = r::resolve_flexible_lengths(x.0, &rows, m);
    let mut row = vec![x.0.raw() as _, m as _, v.len() as u64, e.map_or(0, diag)];
    assert_eq!(v.len(), rows.len());
    for (a, b) in rows.iter().zip(&v) {
        row.extend([
            a.base.raw() as u64,
            a.min.raw() as _,
            a.max.raw() as _,
            a.grow.to_bits() as _,
            a.shrink.to_bits() as _,
            b.raw() as _,
        ]);
    }
    record(20, &row);
    (v.into_iter().map(LayoutUnit).collect(), e)
}

#[test]
fn boundaries_and_seed() {
    let mut seed = 593u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        seed
    };
    // Isolate each rule so another clamped factor or freeze cannot mask it.
    let one = LayoutUnit::from_raw(1);
    let row = |base, min, max| FlexItem {
        base: LayoutUnit::from_raw(base),
        min: LayoutUnit::from_raw(min),
        max: LayoutUnit::from_raw(max),
        grow: 1.,
        shrink: 1.,
    };
    let rule = DistributionRule::CumulativeFloor;
    distribute_phase(one, &[-1., 1.], rule);
    resolve_flexible_lengths(one, &[row(10, 20, 5)], rule);
    resolve_flexible_lengths(LayoutUnit::from_raw(100), &[row(10, 20, 5)], rule);
    resolve_flexible_lengths(
        LayoutUnit::from_raw(60),
        &[row(80, 0, 100), row(40, 0, 100)],
        rule,
    );
    for i in 0..128 {
        let a = next() as i32;
        let b = next() as i32;
        let x = LayoutUnit::from_raw(a);
        let y = LayoutUnit::from_raw(b);
        let _ = (x + y, x - y);
        let p = LayoutPos::from_raw(next() as _);
        let n = next() as i64;
        let d = if i == 0 { 0 } else { next() as i64 };
        snap_span(p, x, n.max(1), d.max(1));
        let sum = LayoutSum(r::LayoutSum::from_raw([i64::MIN, i64::MAX, n][i % 3]));
        sum.add_unit(x);
        sum.sub_unit(y);
        sum.saturate_to_unit();
        let f = f32::from_bits(next() as _);
        let v = f64::from_bits(next());
        let _ = LayoutUnit::from_f64(v, Rounding::Floor);
        let _ = resolve_percent(x, f, Rounding::Ceil);
        mul_div(x, n, d, Rounding::NearestAway);
        record(
            21,
            &[
                v.to_bits(),
                x.0.to_f64().to_bits(),
                r::fits(v, x.0.to_f64()) as _,
            ],
        );
        let pct = r::percent_px(x.0, f);
        record(22, &[a as _, f.to_bits() as _, pct.to_bits()]);
        let rows = vec![
            FlexItem {
                base: x,
                min: LayoutUnit::ZERO,
                max: LayoutUnit::MAX,
                grow: f,
                shrink: 1.
            };
            i % 9
        ];
        for m in [
            DistributionRule::PerItemTrunc,
            DistributionRule::CumulativeFloor,
        ] {
            resolve_flexible_lengths(y, &rows, m);
            distribute_phase(y, &[f, 0.25, 1.], m);
        }
    }
    for (v, w) in [(0.015625, 0.0f64), (0.015626, 0.), (f64::NAN, 0.)] {
        record(21, &[v.to_bits(), w.to_bits(), r::fits(v, w) as _]);
    }
    table_vectors();
}

fn table_vectors() {
    for (i, row) in CONVERSION_TABLE.iter().enumerate() {
        let mut words = vec![
            i as u64,
            row.rounding as _,
            row.site.len() as _,
            row.source.len() as _,
        ];
        words.extend(row.site.bytes().chain(row.source.bytes()).map(u64::from));
        record(23, &words);
    }
}

#[test]
fn review_edges() {
    let u = LayoutUnit::from_raw;
    let f = |base, min, max, grow, shrink| FlexItem {
        base: u(base), min: u(min), max: u(max), grow, shrink,
    };
    for v in [33554432.0, -33554432.015625] {
        let _ = LayoutUnit::from_f64(v, Rounding::Trunc);
        let _ = LayoutUnit::saturating_from_f64(v, Rounding::Trunc);
    }
    mul_div(u(-1), i64::MIN, 1, Rounding::Trunc);
    snap_span(LayoutPos::from_raw(i64::MIN), u(-1), 64, 1);
    for (num, den) in [(0, 1), (1, 0), (1, -1), (i64::MIN, 1)] {
        let origin = r::LayoutPos::from_raw(0);
        let span = std::panic::catch_unwind(|| r::snap_span(origin, Unit::MAX, num, den));
        let edge = std::panic::catch_unwind(|| r::snap_edge(origin, num, den));
        assert!(span.is_err() && edge.is_err());
        record(24, &[num as _, den as _]);
    }
    table_vectors();
    let _ = LayoutUnit::from_f64(0.001, Rounding::Ceil);
    snap_edge(LayoutPos::from_raw(i64::MIN), i64::MAX, 1);
    let max = i32::MAX;
    for rule in [DistributionRule::PerItemTrunc, DistributionRule::CumulativeFloor] {
        distribute_phase(u(5), &[f32::MIN_POSITIVE, 1.], rule);
        resolve_flexible_lengths(u(100), &[f(80, 0, 20, 1., 1.), f(0, 0, 100, 1., 1.)], rule);
        resolve_flexible_lengths(u(100), &[f(80, 0, 20, 1., 1.), f(0, 0, 100, 0.5, 1.)], rule);
        // Exactly one above the maximum separates the reviewer's m36.
        resolve_flexible_lengths(u(11), &[f(0, 0, 10, 1., 1.)], rule);
        resolve_flexible_lengths(u(1), &[f(0, 0, 0, 1., 1.)], rule);
        distribute_phase(u(3), &[1048576., 524288.], rule);
        distribute_phase(u(1048577), &[f32::INFINITY, 1., f32::NEG_INFINITY], rule);
        // Removing the common power of two leaves a 65-bit product.
        distribute_phase(u(max), &[8193., 1. / 1048576.], rule);
        resolve_flexible_lengths(u(0), &[f(1, 0, max, 1., 0.5)], rule);
        resolve_flexible_lengths(u(10000000), &[f(0, 0, max, 0.5, 1.)], rule);
        resolve_flexible_lengths(u(1), &[f(1, 0, max, -1., 1.)], rule);
        resolve_flexible_lengths(u(i32::MIN), &[
            f(1, 0, max, 1., 1.), f(max, 0, max, 0., 0.)
        ], rule);
        resolve_flexible_lengths(u(100), &[f(30, 0, 20, 1., 1.)], rule);
        // First freeze the 80 minimum. Row zero's old violation must
        // clear before the last maximum freezes in the second round.
        resolve_flexible_lengths(u(120), &[
            f(0, 0, 35, 1., 1.), f(0, 80, max, 1., 1.), f(0, 0, 10, 1., 1.)
        ], rule);
    }
}

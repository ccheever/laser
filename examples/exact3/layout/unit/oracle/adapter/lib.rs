// Scratch integration crate. Only the nominal Rust API, FFI argument
// translation and delivery buffers live here. constants.rs comes from K.
#![forbid(unsafe_code)]
extern crate laser_unit as k;
include!("types.rs");
include!("constants.rs");

fn diagnostic(code: u32) -> Option<UnitDiagnostic> {
    use UnitDiagnostic::*;
    match code {
        0 => None,
        1 => Some(NanInput),
        2 => Some(Saturated),
        3 => Some(ZeroDenominator),
        4 => Some(FactorClamped),
        7 => Some(NeedsIntrinsicSize),
        _ => panic!("layout call refused with status {code}"),
    }
}
fn checked(v: k::LuResult) -> Result<LayoutUnit, UnitDiagnostic> {
    diagnostic(v.diagnostic).map_or(Ok(LayoutUnit(v.raw)), Err)
}
pub fn fits(used: f64, offer: f64) -> bool {
    k::lu_fits(used, offer).unwrap()
}
impl LayoutUnit {
    pub const SCALE: i32 = SCALE;
    pub const MIN: Self = Self(LU_MIN);
    pub const MAX: Self = Self(LU_MAX);
    pub const ZERO: Self = Self(LU_ZERO);
    pub fn from_raw(raw: i32) -> Self {
        Self(k::lu_from_raw(raw).unwrap())
    }
    pub fn raw(self) -> i32 {
        k::lu_raw(self.0).unwrap()
    }
    pub fn add(self, rhs: Self) -> Self {
        Self(k::lu_add(self.0, rhs.0).unwrap())
    }
    pub fn sub(self, rhs: Self) -> Self {
        Self(k::lu_sub(self.0, rhs.0).unwrap())
    }
    pub fn from_f32(v: f32, r: Rounding) -> Result<Self, UnitDiagnostic> {
        checked(k::lu_quantize32(v, r as _).unwrap())
    }
    pub fn from_f64(v: f64, r: Rounding) -> Result<Self, UnitDiagnostic> {
        checked(k::lu_quantize(v, r as _).unwrap())
    }
    pub fn saturating_from_f64(v: f64, r: Rounding) -> Result<Self, UnitDiagnostic> {
        checked(k::lu_saturating(v, r as _).unwrap())
    }
    pub fn to_f64(self) -> f64 {
        k::lu_pixels(self.0).unwrap()
    }
}
impl core::ops::Add for LayoutUnit {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        self.add(rhs)
    }
}
impl core::ops::Sub for LayoutUnit {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        self.sub(rhs)
    }
}
impl LayoutSum {
    pub const ZERO: Self = Self(LU_SUM_ZERO);
    pub fn from_raw(raw: i64) -> Self {
        Self(k::lu_sum_from_raw(raw).unwrap())
    }
    pub fn raw(self) -> i64 {
        k::lu_sum_raw(self.0).unwrap()
    }
    pub fn add_unit(self, v: LayoutUnit) -> Self {
        Self(k::lu_sum(self.0, v.0, false).unwrap())
    }
    pub fn sub_unit(self, v: LayoutUnit) -> Self {
        Self(k::lu_sum(self.0, v.0, true).unwrap())
    }
    pub fn saturate_to_unit(self) -> LayoutUnit {
        LayoutUnit(k::lu_narrow(self.0).unwrap())
    }
}
impl LayoutPos {
    pub fn from_raw(raw: i64) -> Self {
        Self(k::lu_pos_from_raw(raw).unwrap())
    }
    pub fn raw(self) -> i64 {
        k::lu_pos_raw(self.0).unwrap()
    }
}
pub fn mul_div(x: LayoutUnit, n: i64, d: i64, r: Rounding) -> (LayoutUnit, Option<UnitDiagnostic>) {
    let v = k::lu_mul_div(x.0, n, d, r as _).unwrap();
    (LayoutUnit(v.raw), diagnostic(v.diagnostic))
}
pub fn resolve_percent(x: LayoutUnit, f: f32, r: Rounding) -> Result<LayoutUnit, UnitDiagnostic> {
    checked(k::lu_resolve(x.0, f, r as _).unwrap())
}
pub fn percent_px(x: LayoutUnit, f: f32) -> f64 {
    k::lu_percent(x.0, f).unwrap()
}
pub fn eval_calc_f64(v: f64, r: Rounding) -> Result<LayoutUnit, UnitDiagnostic> {
    checked(k::lu_eval_calc(v, r as _).unwrap())
}
pub fn snap_edge(x: LayoutPos, n: i64, d: i64) -> i64 {
    let v = k::lu_snap_edge(x.0, n, d).unwrap();
    assert!(v.valid == 1, "display scale must be positive");
    v.origin
}
pub fn snap_span(x: LayoutPos, w: LayoutUnit, n: i64, d: i64) -> (i64, i64) {
    let v = k::lu_snap(x.0, w.0, n, d).unwrap();
    assert!(v.valid == 1, "display scale must be positive");
    (v.origin, v.extent)
}
pub fn distribute_phase(
    x: LayoutUnit,
    f: &[f32],
    r: DistributionRule,
) -> (Vec<LayoutUnit>, Option<UnitDiagnostic>) {
    let mut dst = vec![0; f.len()];
    let status =
        k::lu_distribute(x.0, f, r == DistributionRule::CumulativeFloor, &mut dst).unwrap();
    (
        dst.into_iter().map(LayoutUnit).collect(),
        diagnostic(status),
    )
}
pub fn resolve_flexible_lengths(
    x: LayoutUnit,
    items: &[FlexItem],
    r: DistributionRule,
) -> (Vec<LayoutUnit>, Option<UnitDiagnostic>) {
    let col = |f: fn(&FlexItem) -> LayoutUnit| items.iter().map(|i| f(i).0).collect::<Vec<_>>();
    let grow = items.iter().map(|i| i.grow).collect::<Vec<_>>();
    let shrink = items.iter().map(|i| i.shrink).collect::<Vec<_>>();
    let mut dst = vec![0; items.len()];
    let status = k::lu_flex(
        x.0,
        &col(|i| i.base),
        &col(|i| i.min),
        &col(|i| i.max),
        &grow,
        &shrink,
        r == DistributionRule::CumulativeFloor,
        &mut dst,
    )
    .unwrap();
    (
        dst.into_iter().map(LayoutUnit).collect(),
        diagnostic(status),
    )
}

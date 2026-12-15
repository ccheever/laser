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

// The K ABI takes raw counts and canonicalizes unused payloads in keys.
use core::{cmp::Ordering, fmt, hash::{Hash, Hasher}};

trait Key {
    fn key(&self) -> k::LuKey;
}
macro_rules! comparable {
    ($($ty:ty),+) => {$(
        impl PartialEq for $ty {
            fn eq(&self, other: &Self) -> bool {
                k::lu_equal(&self.key(), &other.key()).unwrap()
            }
        }
        impl Eq for $ty {}
    )+};
}
comparable!(LayoutUnit, LayoutSum, LayoutPos, LayoutSize, LayoutPoint, LayoutRect,
            LayoutSides, Available, Rounding, UnitDiagnostic, DistributionRule);

macro_rules! hashable {
    ($($ty:ty),+) => {$(
        impl Hash for $ty {
            fn hash<H: Hasher>(&self, state: &mut H) {
                state.write_u64(k::lu_hash(&self.key(), 0).unwrap());
            }
        }
    )+};
}
hashable!(LayoutUnit, LayoutSum, LayoutPos, LayoutSize, LayoutPoint, LayoutRect,
          LayoutSides, Available);

macro_rules! scalar {
    ($ty:ident, $default:ident, $raw:ty) => {
        impl Default for $ty {
            fn default() -> Self { Self(k::$default().unwrap()) }
        }
        impl Key for $ty {
            fn key(&self) -> k::LuKey { k::lu_scalar_key(self.0.into()).unwrap() }
        }
        impl Ord for $ty {
            fn cmp(&self, other: &Self) -> Ordering {
                match k::lu_order(self.0.into(), other.0.into()).unwrap() {
                    -1 => Ordering::Less,
                    0 => Ordering::Equal,
                    1 => Ordering::Greater,
                    _ => unreachable!(),
                }
            }
        }
        impl PartialOrd for $ty {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
        }
        impl fmt::Debug for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_tuple(stringify!($ty)).field(&(self.key().a as $raw)).finish()
            }
        }
    };
}
scalar!(LayoutUnit, lu_default_unit, i32);
scalar!(LayoutSum, lu_default_wide, i64);
scalar!(LayoutPos, lu_default_wide, i64);

macro_rules! geometry {
    ($ty:ident, $record:ident, $key:ident, $default:ident, $($field:ident => $word:ident),+) => {
        impl Key for $ty {
            fn key(&self) -> k::LuKey {
                k::$key(k::$record { $($field: self.$field.0),+ }).unwrap()
            }
        }
        impl Default for $ty {
            fn default() -> Self {
                let v = k::$default().unwrap();
                Self { $($field: LayoutUnit(v.$field)),+ }
            }
        }
        impl fmt::Debug for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let v = self.key();
                f.debug_struct(stringify!($ty))
                    $(.field(stringify!($field), &LayoutUnit(v.$word as i32)))+
                    .finish()
            }
        }
    };
}
geometry!(LayoutSize, LuSize, lu_size_key, lu_default_size, width=>a, height=>b);
geometry!(LayoutPoint, LuPoint, lu_point_key, lu_default_point, x=>a, y=>b);
geometry!(LayoutRect, LuRect, lu_rect_key, lu_default_rect, x=>a, y=>b, width=>c, height=>d);
geometry!(LayoutSides, LuSides, lu_sides_key, lu_default_sides, top=>a, right=>b, bottom=>c, left=>d);

impl Key for Available {
    fn key(&self) -> k::LuKey {
        let (tag, raw) = match self {
            Self::Definite(v) => (0, v.0),
            Self::MinContent => (1, 0),
            Self::MaxContent => (2, 0),
        };
        k::lu_available_fields(tag, raw).unwrap()
    }
}
impl Default for Available {
    fn default() -> Self {
        let v = k::lu_default_available_key().unwrap();
        match v.a {
            0 => Self::Definite(LayoutUnit(v.b as i32)),
            1 => Self::MinContent,
            2 => Self::MaxContent,
            _ => unreachable!(),
        }
    }
}
impl fmt::Debug for Available {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let v = self.key();
        match v.a {
            0 => f.debug_tuple("Definite").field(&LayoutUnit(v.b as i32)).finish(),
            1 => f.write_str("MinContent"),
            2 => f.write_str("MaxContent"),
            _ => unreachable!(),
        }
    }
}
macro_rules! tag {
    ($($ty:ty),+) => {$(
        impl Key for $ty {
            fn key(&self) -> k::LuKey { k::lu_scalar_key(*self as i64).unwrap() }
        }
    )+};
}
tag!(Rounding, UnitDiagnostic, DistributionRule);

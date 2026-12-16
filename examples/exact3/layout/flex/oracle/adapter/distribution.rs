use crate::geometry::U;
#[cfg(test)]
use crate::geometry::ZERO;
use exact_layout::{LayoutRefusal, UnitDiagnostic};
use exact_layout_unit::FlexItem;
use flex_k as k;

pub(crate) fn factor(v: f32) -> f64 {
    k::fx_factor(v).unwrap()
}

// Isolated groups still have the original Rust layout caller. In the linked
// solver only the private Rust distribution tests need its field names.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Target {
    pub css: FlexItem,
    pub size: U,
    pub through: f64,
    sign: i32,
    frozen: u32,
}

impl Target {
    pub fn new(css: FlexItem) -> Self {
        let t = k::fx_target(
            css.base.raw(),
            css.min.raw(),
            css.max.raw(),
            css.grow.to_bits(),
            css.shrink.to_bits(),
        )
        .unwrap();
        Self {
            css,
            size: U::from_raw(t.size),
            through: f64::from_bits(t.through),
            sign: t.sign,
            frozen: t.frozen,
        }
    }

    fn row(&self) -> k::FxTarget {
        k::FxTarget {
            through: self.through.to_bits(),
            sign: self.sign,
            base: self.css.base.raw(),
            low: self.css.min.raw(),
            high: self.css.max.raw(),
            grow: self.css.grow.to_bits(),
            shrink: self.css.shrink.to_bits(),
            size: self.size.raw(),
            frozen: self.frozen,
        }
    }

    pub fn hypothetical(&self) -> U {
        U::from_raw(k::fx_hypothetical(&self.row()).unwrap())
    }
}

pub(crate) struct PhaseShares(k::FxShares);

impl Default for PhaseShares {
    fn default() -> Self {
        Self::new(0)
    }
}

impl PhaseShares {
    pub fn new(remaining: i64) -> Self {
        Self(k::fx_shares(remaining).unwrap())
    }
    pub fn next(&mut self, weight: f64, through: f64) -> i64 {
        k::fx_next(&mut self.0, weight, through).unwrap()
    }
}

pub(crate) struct Resolution(k::FxResolution);

impl Resolution {
    pub fn new(capacity: i64, growing: bool) -> Self {
        Self(k::fx_start(capacity, growing).unwrap())
    }

    #[cfg(test)]
    pub fn step(&mut self, items: &mut [Target]) -> bool {
        self.try_step(items).unwrap()
    }

    pub fn try_step(&mut self, items: &mut [Target]) -> Result<bool, LayoutRefusal> {
        let n = u32::try_from(items.len()).map_err(|_| LayoutRefusal::UnsupportedSpace)?;
        let status = if let Some(t) = items.get_mut(self.0.index as usize) {
            let mut row = t.row();
            let status = k::fx_advance(&mut self.0, &mut row, n)
                .map_err(|_| LayoutRefusal::UnsupportedSpace)?;
            t.size = U::from_raw(row.size);
            t.through = f64::from_bits(row.through);
            t.sign = row.sign;
            t.frozen = row.frozen;
            status
        } else {
            k::fx_boundary(&mut self.0, n).map_err(|_| LayoutRefusal::UnsupportedSpace)?
        };
        match status {
            1 => Ok(false),
            2 => Ok(true),
            3 => Err(LayoutRefusal::InvalidLength(UnitDiagnostic::Saturated)),
            _ => Err(LayoutRefusal::UnsupportedSpace),
        }
    }
}

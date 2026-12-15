use alloc::vec::Vec;
use core::{cell::RefCell, ops::Range};
use exact_layout::*;
use gd_tracks::{ffi as k, session::host::Session};

pub(crate) const ONE_FR: i128 = 1 << 43;

fn wide(v: i128) -> k::GdWide {
    k::GdWide {
        lo: v as u64,
        hi: (v >> 64) as i64,
    }
}
fn integer(v: k::GdWide) -> i128 {
    ((v.hi as i128) << 64) | v.lo as i128
}
fn u(v: i32) -> LayoutUnit {
    LayoutUnit::from_raw(v)
}

pub(crate) fn unit(raw: i64) -> LayoutUnit {
    u(k::gd_unit(raw).unwrap())
}
pub(crate) fn share(total: i64, weight: i128, denominator: i128) -> i64 {
    let w = wide(weight);
    let d = wide(denominator);
    match k::gd_share_refusal(total, w, d, cfg!(debug_assertions)).unwrap() {
        0 => k::gd_share(total, w, d).unwrap(),
        1 => panic!("attempt to multiply with overflow"),
        2 => panic!("attempt to divide by zero"),
        3 => panic!("attempt to divide with overflow"),
        _ => unreachable!(),
    }
}
pub(crate) fn add_fr_weight(sum: i128, weight: i128) -> i128 {
    integer(k::gd_add_fr_weight(wide(sum), wide(weight)).unwrap())
}
pub(crate) struct FrRemainder(k::GdFrRemainder);
impl Default for FrRemainder {
    fn default() -> Self {
        Self(k::gd_fr_remainder_default().unwrap())
    }
}
impl FrRemainder {
    pub fn expand(&mut self, space: i64, sum: i128, weight: i128, base: LayoutUnit) -> LayoutUnit {
        u(
            k::gd_fr_remainder_expand(&mut self.0, space, wide(sum), wide(weight), base.raw())
                .unwrap(),
        )
    }
}

fn length(w: &[u32]) -> k::LaLengthValue {
    k::LaLengthValue {
        tag: w[0],
        word: w[1],
        percent: k::LaAuthoredPercentage {
            coeff_lo: w[2],
            coeff_hi: w[3],
            exponent: w[4] as i32,
        },
    }
}
fn spec(t: &GridTrackSize) -> k::LaGridTrackSize {
    let w = spec_words(t);
    k::LaGridTrackSize {
        tag: w[0],
        fr: f32::from_bits(w[1]),
        lengths: k::LaLengthPair {
            first: length(&w[2..]),
            second: length(&w[7..]),
        },
        ..Default::default()
    }
}
fn resolve(t: &GridTrackSize, basis: Option<LayoutUnit>, calc: &CalcTable) -> k::GdTrackResult {
    let (a, b) = match t {
        GridTrackSize::MinMax(pair) => (spec(&pair.0), spec(&pair.1)),
        _ => Default::default(),
    };
    let (data, comparisons) = calc_data(calc);
    let basis = k::LaOptionalUnit {
        present: basis.is_some(),
        raw: basis.unwrap_or_default().raw(),
    };
    k::gd_track_resolve(&spec(t), &a, &b, basis, &data, comparisons).unwrap()
}
fn check(d: u32) -> Result<(), UnitDiagnostic> {
    match d {
        0 => Ok(()),
        1 => Err(UnitDiagnostic::NanInput),
        2 => Err(UnitDiagnostic::Saturated),
        5 => panic!("calculation index out of bounds"),
        7 => Err(UnitDiagnostic::NeedsIntrinsicSize),
        _ => unreachable!(),
    }
}
pub(crate) fn counting_breadth(
    t: &GridTrackSize,
    basis: Option<LayoutUnit>,
    calc: &CalcTable,
) -> Result<i64, UnitDiagnostic> {
    let result = k::gd_track_count(&resolve(t, basis, calc)).unwrap();
    check(result.diagnostic)?;
    Ok(result.raw)
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Breadth {
    Fixed(LayoutUnit),
    Auto,
    MinContent,
    MaxContent,
    Fit(LayoutUnit),
    Flex(i128),
}
impl Breadth {
    fn decode(tag: u32, raw: i32, lo: u64, hi: i64) -> Self {
        match tag {
            0 => Self::Fixed(u(raw)),
            1 => Self::Auto,
            2 => Self::MinContent,
            3 => Self::MaxContent,
            4 => Self::Fit(u(raw)),
            5 => Self::Flex(integer(k::GdWide { lo, hi })),
            _ => unreachable!(),
        }
    }
    fn encode(self) -> (u32, i32, k::GdWide) {
        let zero = wide(0);
        match self {
            Self::Fixed(n) => (0, n.raw(), zero),
            Self::Auto => (1, 0, zero),
            Self::MinContent => (2, 0, zero),
            Self::MaxContent => (3, 0, zero),
            Self::Fit(n) => (4, n.raw(), zero),
            Self::Flex(w) => (5, 0, wide(w)),
        }
    }
}

pub(crate) struct Track {
    pub min: Breadth,
    pub max: Breadth,
    pub base: LayoutUnit,
    pub limit: Option<LayoutUnit>,
    pub start: i64,
    pub collapsed: bool,
    pub fr_frozen: bool,
    growing_limit_group: usize,
}
impl Track {
    fn encode(&self) -> k::GdTrack {
        let (min_tag, min_raw, a) = self.min.encode();
        let (max_tag, max_raw, b) = self.max.encode();
        k::GdTrack {
            min_tag,
            min_raw,
            min_weight_lo: a.lo,
            min_weight_hi: a.hi,
            max_tag,
            max_raw,
            max_weight_lo: b.lo,
            max_weight_hi: b.hi,
            base: self.base.raw(),
            has_limit: self.limit.is_some() as u8,
            limit: self.limit.unwrap_or_default().raw(),
            start: self.start,
            collapsed: self.collapsed as u8,
            fr_frozen: self.fr_frozen as u8,
            growing_limit_group: self.growing_limit_group as u32,
        }
    }
    fn decode(t: k::GdTrack) -> Self {
        Self {
            min: Breadth::decode(t.min_tag, t.min_raw, t.min_weight_lo, t.min_weight_hi),
            max: Breadth::decode(t.max_tag, t.max_raw, t.max_weight_lo, t.max_weight_hi),
            base: u(t.base),
            limit: (t.has_limit != 0).then(|| u(t.limit)),
            start: t.start,
            collapsed: t.collapsed != 0,
            fr_frozen: t.fr_frozen != 0,
            growing_limit_group: t.growing_limit_group as usize,
        }
    }
    pub fn new(
        index: i64,
        explicit: (usize, Option<&GridTrackSize>),
        implicit: &[GridTrackSize],
        basis: Option<LayoutUnit>,
        calc: &CalcTable,
    ) -> Result<(Self, bool), UnitDiagnostic> {
        let (count, ex) = explicit;
        let slot =
            k::gd_track_select_wide(index, count as u64, ex.is_some(), implicit.len() as u64)
                .unwrap();
        let t = match slot {
            u64::MAX => ex.unwrap(),
            0xfffffffffffffffe => &GridTrackSize::Auto,
            i => &implicit[i as usize],
        };
        let r = resolve(t, basis, calc);
        check(r.diagnostic)?;
        Ok((Self::decode(r.track), r.cyclic != 0))
    }
    pub fn collapsed() -> Self {
        Self::decode(k::gd_track_collapsed().unwrap())
    }
    pub fn weight(&self) -> i128 {
        integer(k::gd_track_weight(&self.encode()).unwrap())
    }
    pub fn limit(&self) -> LayoutUnit {
        u(k::gd_track_limit(&self.encode()).unwrap())
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Contribution {
    pub baseline: Option<(bool, [LayoutUnit; 2])>,
    pub specified_size: bool,
    pub cap_automatic_minimum: bool,
    pub minimum: LayoutUnit,
    pub authored_minimum: LayoutUnit,
    pub explicit_minimum: LayoutUnit,
    pub min_content: LayoutUnit,
    pub max_content: LayoutUnit,
    pub fixed_max: Option<LayoutUnit>,
}
impl Default for Contribution {
    fn default() -> Self {
        let c = k::gd_contribution_default().unwrap();
        Self {
            baseline: (c.has_baseline != 0)
                .then(|| (c.last != 0, [u(c.baseline_min), u(c.baseline_max)])),
            specified_size: c.specified_size != 0,
            cap_automatic_minimum: c.cap_automatic_minimum != 0,
            minimum: u(c.minimum),
            authored_minimum: u(c.authored_minimum),
            explicit_minimum: u(c.explicit_minimum),
            min_content: u(c.min_content),
            max_content: u(c.max_content),
            fixed_max: (c.has_fixed_max != 0).then(|| u(c.fixed_max)),
        }
    }
}
impl Contribution {
    fn encode(self) -> k::GdContribution {
        let (last, [a, b]) = self.baseline.unwrap_or_default();
        k::GdContribution {
            has_baseline: self.baseline.is_some() as u8,
            last: last as u8,
            baseline_min: a.raw(),
            baseline_max: b.raw(),
            specified_size: self.specified_size as u8,
            cap_automatic_minimum: self.cap_automatic_minimum as u8,
            minimum: self.minimum.raw(),
            authored_minimum: self.authored_minimum.raw(),
            explicit_minimum: self.explicit_minimum.raw(),
            min_content: self.min_content.raw(),
            max_content: self.max_content.raw(),
            has_fixed_max: self.fixed_max.is_some() as u8,
            fixed_max: self.fixed_max.unwrap_or_default().raw(),
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum IntrinsicStage {
    Minimum,
    MinContent,
    MaxAuto,
    MaxContent,
    MinLimit,
    MaxLimit,
}
impl IntrinsicStage {
    pub fn next(self) -> Option<Self> {
        match k::gd_intrinsic_stage_next(self as u32).unwrap() {
            0 => Some(Self::Minimum),
            1 => Some(Self::MinContent),
            2 => Some(Self::MaxAuto),
            3 => Some(Self::MaxContent),
            4 => Some(Self::MinLimit),
            5 => Some(Self::MaxLimit),
            6 => None,
            _ => unreachable!(),
        }
    }
    pub fn grows_base(self) -> bool {
        k::gd_intrinsic_stage_grows_base(self as u32).unwrap()
    }
    pub fn value(
        self,
        c: Contribution,
        constrained: bool,
        max_content: bool,
        spanning: bool,
        flexible: bool,
    ) -> LayoutUnit {
        u(k::gd_intrinsic_stage_value(
            self as u32,
            &c.encode(),
            constrained,
            max_content,
            spanning,
            flexible,
        )
        .unwrap())
    }
    pub fn single_track_limit(self, t: &Track, target: LayoutUnit, flexible: bool) -> Option<i64> {
        let r = k::gd_intrinsic_stage_single_track_limit(
            self as u32,
            &t.encode(),
            target.raw(),
            flexible,
        )
        .unwrap();
        (r.present != 0).then_some(r.value)
    }
    pub fn apply_single_track_base(self, t: &mut Track, target: LayoutUnit, flexible: bool) {
        let mut row = t.encode();
        k::gd_intrinsic_stage_apply_single_track_base(
            self as u32,
            &mut row,
            target.raw(),
            flexible,
        )
        .unwrap();
        t.base = u(row.base);
    }
    pub fn apply(self, t: &mut Track, proposed: i64, group: usize) {
        let mut row = t.encode();
        let selected = k::gd_intrinsic_stage_apply_wide(
            self as u32,
            &mut row,
            proposed,
            group as u64,
            t.growing_limit_group as u64,
        )
        .unwrap();
        *t = Track::decode(row);
        t.growing_limit_group = selected as usize;
    }
}

fn session() -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    s
}
pub(crate) struct PlannedTracks(RefCell<Session>);
impl Default for PlannedTracks {
    fn default() -> Self {
        let mut s = session();
        assert!(s.init_plan(0).unwrap());
        Self(RefCell::new(s))
    }
}
impl PlannedTracks {
    pub fn is_empty(&self) -> bool {
        self.0.borrow_mut().empty(0).unwrap()
    }
    pub fn ensure_len(&mut self, len: usize) {
        assert!(self.0.get_mut().ensure(0, len.try_into().unwrap()).unwrap())
    }
    pub fn or_insert(&mut self, index: usize, value: i64) {
        assert!(self
            .0
            .get_mut()
            .publish(
                0,
                &[1, 0, 1, u32::try_from(index).unwrap() as u64, value as u64]
            )
            .unwrap());
    }
    pub fn max_insert(&mut self, index: usize, value: i64) {
        assert!(self
            .0
            .get_mut()
            .publish(
                0,
                &[1, 0, 2, u32::try_from(index).unwrap() as u64, value as u64]
            )
            .unwrap());
    }
    pub fn pop(&mut self) -> Option<(usize, i64)> {
        let mut dst = [0; 2];
        self.0
            .get_mut()
            .pop(0, &mut dst)
            .unwrap()
            .then(|| (dst[0] as usize, dst[1] as i64))
    }
}

pub(crate) struct Spread(Session);
impl Spread {
    pub fn new(
        range: Range<usize>,
        stage: IntrinsicStage,
        target: LayoutUnit,
        gap: LayoutUnit,
        flexible: bool,
        group: usize,
    ) -> Self {
        let mut s = session();
        assert!(s
            .begin_wide(
                0,
                range.start.try_into().unwrap(),
                range.end.try_into().unwrap(),
                stage as u32,
                target.raw(),
                gap.raw(),
                flexible,
                group as u64
            )
            .unwrap());
        Self(s)
    }
    pub fn step(
        &mut self,
        tracks: &[Track],
        planned: &mut PlannedTracks,
        #[cfg(debug_assertions)] budget: &mut Budget,
    ) -> bool {
        let at = self
            .0
            .requested_in(0, tracks.len().try_into().unwrap())
            .unwrap();
        assert_ne!(at, u32::MAX - 1, "track index out of bounds");
        let mut row = [0; 9];
        if at != u32::MAX {
            let t = tracks[at as usize].encode();
            row = [
                t.min_tag as u64,
                t.max_tag as u64,
                t.max_raw as u64,
                t.max_weight_lo,
                t.max_weight_hi as u64,
                t.base as u64,
                t.has_limit as u64,
                t.limit as u64,
                tracks[at as usize].growing_limit_group as u64,
            ];
        }
        let mut action = [0; 5];
        let done = self.0.advance(0, &row, &mut action).unwrap();
        assert!(planned.0.get_mut().publish(0, &action).unwrap());
        #[cfg(debug_assertions)]
        {
            budget.layout_work.grid_limit_tracks += u32::try_from(action[1]).unwrap();
        }
        done
    }
}

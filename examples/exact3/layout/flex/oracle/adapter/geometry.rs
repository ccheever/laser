#[cfg(exact_core_no_std)]
use crate::no_std_prelude::*;
use exact_layout::*;
use flex_k as k;

pub(crate) type U = LayoutUnit;
pub(crate) const ZERO: U = U::ZERO;
fn u(n: u32) -> U {
    U::from_raw(n as i32)
}
fn pair(n: [U; 2]) -> k::FxPair {
    k::FxPair {
        x: n[0].raw(),
        y: n[1].raw(),
    }
}
fn flags(n: u32) -> [bool; 2] {
    [n & 1 != 0, n & 2 != 0]
}
fn positions(p: k::FxPair) -> [usize; 2] {
    [p.x as usize, p.y as usize]
}
fn alignment(t: u32) -> AlignItems {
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
    ][t as usize]
}
fn check(t: u32) -> Result<(), UnitDiagnostic> {
    match t {
        0 => Ok(()),
        1 => Err(UnitDiagnostic::NanInput),
        2 => Err(UnitDiagnostic::Saturated),
        7 => Err(UnitDiagnostic::NeedsIntrinsicSize),
        _ => panic!("invalid geometry call"),
    }
}

pub(crate) fn unit(raw: i64) -> U {
    U::from_raw(k::fx_unit(raw).unwrap())
}
#[allow(dead_code)]
pub(crate) fn vertical(w: Writing) -> bool {
    k::fx_vertical(w.mode as u32).unwrap()
}
pub(crate) fn physical(axis: usize, w: Writing) -> usize {
    k::fx_physical(axis as u32, w.mode as u32).unwrap() as usize
}
pub(crate) fn dimensions(size: LayoutSize, w: Writing) -> [U; 2] {
    let p = k::fx_dimensions(size.width.raw(), size.height.raw(), w.mode as u32).unwrap();
    [U::from_raw(p.x), U::from_raw(p.y)]
}
pub(crate) fn physical_size(a: [U; 2], w: Writing) -> LayoutSize {
    let p = k::fx_physical_size(a[0].raw(), a[1].raw(), w.mode as u32).unwrap();
    LayoutSize {
        width: U::from_raw(p.x),
        height: U::from_raw(p.y),
    }
}
pub(crate) fn axis_sides(a: usize, w: Writing) -> [usize; 2] {
    positions(k::fx_axis_sides(a as u32, w.mode as u32).unwrap())
}
pub(crate) fn side_array(s: LayoutSides) -> [U; 4] {
    [s.top, s.right, s.bottom, s.left]
}
pub(crate) fn outer([top, right, bottom, left]: [U; 4]) -> LayoutSides {
    LayoutSides {
        top,
        right,
        bottom,
        left,
    }
}

#[derive(Clone, Copy)]
pub(crate) struct BoxMetrics {
    pub padding: LayoutSides,
    pub border: LayoutSides,
    pub edges: [U; 2],
    pub size: [Option<U>; 2],
    pub min: [U; 2],
    pub max: [Option<U>; 2],
    ratio: Option<AspectRatio>,
    ratio_edges: [U; 2],
}
fn optional(m: &MetricWords, begin: usize, mask: usize) -> [Option<U>; 2] {
    core::array::from_fn(|i| (m[mask] & (1 << i) != 0).then_some(u(m[begin + i])))
}
impl BoxMetrics {
    fn read(m: &MetricWords) -> Self {
        Self {
            padding: outer(core::array::from_fn(|i| u(m[i]))),
            border: outer(core::array::from_fn(|i| u(m[i + 4]))),
            edges: [u(m[8]), u(m[9])],
            min: [u(m[10]), u(m[11])],
            size: optional(m, 12, 16),
            max: optional(m, 14, 17),
            ratio_edges: [u(m[18]), u(m[19])],
            ratio: (m[20] != 0).then_some(AspectRatio::new(
                f32::from_bits(m[31]),
                f32::from_bits(m[32]),
            )),
        }
    }
    pub fn new(
        s: &BoxStyle,
        basis: [Option<U>; 2],
        inline: Option<U>,
        calc: &CalcTable,
        include: bool,
    ) -> Result<Self, UnitDiagnostic> {
        let mut dst = [0; 33];
        check(
            k::fx_box_new(
                &style_words(s, basis, inline, calc, include),
                &calc_words(calc),
                &mut dst,
            )
            .unwrap(),
        )?;
        Ok(Self::read(&dst))
    }
    pub fn clamp(&self, axis: usize, v: U) -> U {
        U::from_raw(k::fx_metrics_clamp(axis as u32, v.raw(), &metric_words(self)).unwrap())
    }
    pub fn ratio(&self, s: &BoxStyle, to: usize, from: U) -> Option<U> {
        let v = k::fx_metrics_ratio(
            to as u32,
            s.writing.mode as u32,
            from.raw(),
            &metric_words(self),
        )
        .unwrap();
        (v != 0).then_some(U::from_raw(v as i32))
    }
}
#[derive(Clone, Copy)]
pub(crate) struct Container {
    pub metrics: BoxMetrics,
    pub inner: [Option<U>; 2],
    pub definite: [bool; 2],
    pub ratio_axis: Option<usize>,
    pub main: usize,
    pub reverse: [bool; 2],
    pub flex_reverse: [bool; 2],
    pub gap: [U; 2],
    pub writing: Writing,
}
impl Container {
    fn read(m: &MetricWords, writing: Writing) -> Self {
        Self {
            metrics: BoxMetrics::read(m),
            inner: optional(m, 21, 23),
            definite: flags(m[24]),
            ratio_axis: [None, Some(0), Some(1)][m[25] as usize],
            main: m[26] as usize,
            reverse: flags(m[27]),
            flex_reverse: flags(m[28]),
            gap: [u(m[29]), u(m[30])],
            writing,
        }
    }
    pub fn new(
        s: &BoxStyle,
        space: &ConstraintSpace,
        calc: &CalcTable,
    ) -> Result<Self, UnitDiagnostic> {
        let mut dst = [0; 33];
        check(
            k::fx_container_new(
                &container_words(s, space, calc),
                &calc_words(calc),
                &mut dst,
            )
            .unwrap(),
        )?;
        Ok(Self::read(&dst, s.writing))
    }
    pub fn used_inner(&self, axis: usize, content: U) -> U {
        U::from_raw(k::fx_used_inner(axis as u32, content.raw(), &state_words(self)).unwrap())
    }
    pub fn set_intrinsic_inline(
        &mut self,
        s: &BoxStyle,
        border: U,
        transfer: bool,
        calc: &CalcTable,
    ) -> Result<(), UnitDiagnostic> {
        let mut m = state_words(self);
        let d = style_words(s, [None; 2], None, calc, true);
        let status =
            k::fx_set_intrinsic_inline(&d, &calc_words(calc), border.raw(), transfer, &mut m)
                .unwrap();
        *self = Self::read(&m, self.writing);
        check(status)
    }
    fn mask(&self, item: bool) -> [Option<U>; 2] {
        let present = bits(self.inner.map(|v| v.is_some()));
        let m = k::fx_basis(present, bits(self.definite), item).unwrap();
        core::array::from_fn(|i| self.inner[i].filter(|_| m & (1 << i) != 0))
    }
    pub fn basis(&self) -> [Option<U>; 2] {
        self.mask(false)
    }
    pub fn item_basis(&self) -> [Option<U>; 2] {
        self.mask(true)
    }
    pub fn sides(&self, axis: usize) -> [usize; 2] {
        positions(k::fx_sides(axis as u32, self.writing.mode as u32, bits(self.reverse)).unwrap())
    }
    pub fn point(&self, pos: [i64; 2], child: [U; 2], inner: [U; 2]) -> LayoutPoint {
        let start = |v: LayoutSides| pair([v.left, v.top]);
        let p = k::fx_point(
            self.writing.mode as u32,
            bits(self.reverse),
            pos[0],
            pos[1],
            pair(child),
            pair(inner),
            start(self.metrics.padding),
            start(self.metrics.border),
        )
        .unwrap();
        LayoutPoint {
            x: U::from_raw(p.x),
            y: U::from_raw(p.y),
        }
    }
    pub fn physical_reverse(&self) -> [bool; 2] {
        flags(k::fx_physical_reverse(self.writing.mode as u32, bits(self.reverse)).unwrap())
    }
}

pub(crate) fn align(s: &BoxStyle, item: &BoxStyle) -> AlignItems {
    alignment(k::fx_align(s.align_items as u32, item.align_self as u32).unwrap())
}
pub fn cross_alignment(s: &BoxStyle, item: &BoxStyle, cross: usize) -> (AlignItems, bool) {
    let [a, b, c, d, e, f, g, h] = cross_words(s, item, cross);
    let v = k::fx_cross_style(a, b, c, d, e, f, g, h).unwrap();
    (alignment(v.alignment), v.stretch != 0)
}
pub(crate) fn solver(s: &BoxStyle) -> Solver {
    [Solver::Block, Solver::Flex, Solver::Grid, Solver::Table]
        [k::fx_solver(s.display as u32).unwrap() as usize]
}

// K decides when storage grows, which entry moves and what remains live.
// The allocation belongs to the enclosing Rust frame until its K port lands.
pub(crate) struct SourceOrder {
    state: k::FxSourceOrder,
    backing: Backing,
}
enum Backing {
    Inline([u64; 4]),
    Heap(Vec<u64>),
}
impl Default for SourceOrder {
    fn default() -> Self {
        Self {
            state: k::fx_source_order(0).unwrap(),
            backing: Backing::Inline([0; 4]),
        }
    }
}
impl SourceOrder {
    pub(crate) fn len(&self) -> usize {
        k::fx_source_len(self.state).unwrap() as usize
    }
    pub(crate) fn is_empty(&self) -> bool {
        k::fx_source_empty(self.state).unwrap()
    }
    pub(crate) fn push_back(&mut self, node: NodeKey, hint: usize) {
        let key = u64::from(node.index) | (u64::from(node.generation) << 32);
        loop {
            let rows: &mut [u64] = match &mut self.backing {
                Backing::Inline(v) => v,
                Backing::Heap(v) => v,
            };
            let result =
                k::fx_source_push_back(&mut self.state, rows, key, hint.try_into().unwrap())
                    .unwrap();
            match result {
                0 => return,
                u32::MAX => panic!("invalid source order"),
                n => {
                    let mut extended = vec![0; n as usize];
                    assert!(k::fx_source_relocate(&mut self.state, rows, &mut extended).unwrap());
                    self.backing = Backing::Heap(extended);
                }
            }
        }
    }
    pub(crate) fn pop_front(&mut self) -> Option<NodeKey> {
        let mut dst = [0];
        let rows: &[u64] = match &self.backing {
            Backing::Inline(v) => v,
            Backing::Heap(v) => v,
        };
        match k::fx_source_pop_front(&mut self.state, rows, &mut dst).unwrap() {
            0 => None,
            1 => Some(NodeKey {
                index: dst[0] as u32,
                generation: (dst[0] >> 32) as u32,
            }),
            _ => panic!("invalid source order"),
        }
    }
}

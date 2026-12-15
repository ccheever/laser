//! Resumable grid placement, sizing and alignment (LLP 1186 E3, E4).
#![cfg_attr(exact_core_no_std, no_std)]
#![forbid(unsafe_code)]

extern crate alloc;
#[cfg(exact_core_no_std)]
#[allow(unused_imports)]
pub(crate) mod no_std_prelude {
    pub use alloc::{
        borrow::ToOwned,
        boxed::Box,
        format,
        string::{String, ToString},
        vec,
        vec::Vec,
    };
}
#[cfg(exact_core_no_std)]
#[allow(unused_imports)]
use no_std_prelude::*;
mod geometry;
mod lanes;
mod named_lines;
mod oof;
mod placement;
mod position;
mod repeat;
mod simple_inline;
mod sizing;
mod style;
mod tracks;

use alloc::collections::BTreeMap;
use exact_layout::*;
use geometry::*;
pub use named_lines::{valid_name as is_grid_line_name, GridLineNames};
pub use placement::MAX_GRID_TRACKS;
use placement::{Item, Placement};
use position::Positioned;
pub use repeat::auto_repeat_count;
use repeat::RepeatPlan;
use simple_inline::support::ChildFragments;
use sizing::{AxisSizing, Progress};
use style::{as_self, resolve_alignment, ContentAlign};
use tracks::{unit, Contribution};
enum Phase {
    Initialize,
    PrepareRepeat(usize),
    Place,
    Size(usize),
    ReviewInline,
    Layout,
    Position,
    Forward(usize, bool),
    OutOfFlow,
    Publish,
    Release,
}

struct RowMeasureSpec {
    space: ConstraintSpace,
    exact_only: bool,
    fit_offer: Option<Available>,
}

struct RowMeasured {
    id: FragmentId,
    space: ConstraintSpace,
    exact_only: bool,
    fit_offer: Option<Available>,
}

enum Pending {
    Contribution(usize, usize, Option<RowMeasureSpec>),
    FitInline(usize, ItemGeometry, bool, Available),
    Layout(usize, ItemGeometry),
    PositionedIntrinsic(Positioned),
    PositionedLayout(Positioned),
}

#[derive(Default)]
struct GridBaselines {
    first: Option<((usize, usize), LayoutUnit)>,
    last: Option<((usize, usize), LayoutUnit)>,
    shared: [Distances; 2],
    shared_last: [Distances; 2],
}

struct LaidOutItem {
    id: FragmentId,
    geometry: ItemGeometry,
}

#[derive(Clone, Copy)]
struct InlineContribution {
    initial: Contribution,
    revised: Option<(bool, Contribution)>,
}

pub struct GridFrame {
    children_of: fn(NodeKey) -> BoxChildren,
    kind: QuestionKind,
    phase: Phase,
    pending: Option<Pending>,
    geometry: Option<BoxGeometry>,
    placement: Option<Placement>,
    repeats: [RepeatPlan; 2],
    axes: [Option<AxisSizing>; 2],
    intrinsic_min: Option<LayoutUnit>,
    inline_contributions: Vec<(usize, InlineContribution)>,
    inline_cursor: usize,
    row_dependent_columns: bool,
    reviewed_columns: bool,
    repeat_columns: bool,
    repeated_for_intrinsic: bool,
    index: usize,
    refs: ChildFragments,
    laid_out: Vec<LaidOutItem>,
    laid_out_held_from: usize,
    row_measured: Vec<Option<RowMeasured>>,
    children: ChildList,
    out_of_flow: Vec<OutOfFlow>,
    positioned: Forwarded,
    baselines: GridBaselines,
    overflow: LayoutRect,
    scroll_content: Option<ScrollContent>,
    measured_block: bool,
    lanes: Option<Box<lanes::LanesFrame>>,
}
use gd_native::frame::ffi as k;
fn raw(u: LayoutUnit) -> i64 {
    u.raw().into()
}
fn from_word(n: i64) -> LayoutUnit {
    LayoutUnit::from_raw(n.try_into().unwrap())
}
fn optional(u: Option<LayoutUnit>) -> i64 {
    u.map_or(2147483648, raw)
}
fn unpack(n: i64) -> Option<LayoutUnit> {
    i32::try_from(n).ok().map(LayoutUnit::from_raw)
}
fn sum(a: LayoutUnit, b: LayoutUnit) -> LayoutUnit {
    LayoutUnit::from_raw(k::gd_frame_extent(a.raw(), b.raw()).unwrap())
}
fn intrinsic(q: &QuestionKind) -> bool {
    matches!(q, QuestionKind::Intrinsic(_))
}
fn orthogonal(a: Writing, b: Writing) -> bool {
    k::gd_frame_axes(a.mode as u32, b.mode as u32, 0).unwrap() & 2 != 0
}
fn content(o: Overflow) -> bool {
    matches!(o, Overflow::Visible | Overflow::Clip)
}
pub fn register_grid(registry: &mut SolverRegistry) {
    registry.grid = |_, kind| Ok(Box::new(GridFrame::new(kind)));
}
pub fn register_measured_grid(registry: &mut SolverRegistry) {
    registry.grid = |_, kind| {
        Ok(Box::new(GridFrame::create(
            kind,
            k::gd_register_measured_grid().unwrap(),
        )))
    };
}
impl Drop for GridFrame {
    fn drop(&mut self) {
        let Some(arena) = &self.refs.arena else {
            return;
        };
        let mask = k::gd_frame_drop(
            self.laid_out_held_from as u64,
            self.laid_out.len() as u64,
            self.row_measured.len() as u64,
            self.placement.is_some() as u32,
        )
        .unwrap();
        if mask & 1 != 0 {
            let held = arena.clone();
            let ids: Vec<_> = self
                .laid_out
                .drain(self.laid_out_held_from..)
                .map(|x| x.id)
                .collect();
            arena.retire_values(ids.into_iter().map(move |id| held.release(id)));
        }
        if mask & 2 != 0 {
            retire_rows(&mut self.row_measured, arena);
        }
        if mask & 4 != 0 {
            self.placement.as_mut().unwrap().retire(arena);
        }
    }
}
fn retire_rows(rows: &mut Vec<Option<RowMeasured>>, arena: &FragmentArena) {
    let ids: Vec<_> = core::mem::take(rows)
        .into_iter()
        .flatten()
        .map(|x| x.id)
        .collect();
    if !ids.is_empty() {
        let held = arena.clone();
        arena.retire_values(ids.into_iter().map(move |id| held.release(id)));
    }
}
impl GridFrame {
    pub fn new(kind: &QuestionKind) -> Self {
        Self::create(kind, k::gd_register_grid().unwrap())
    }
    fn create(kind: &QuestionKind, mode: u32) -> Self {
        let mut init = [0; 10];
        assert_eq!(k::gd_frame_new(mode, &mut init).unwrap(), 1);
        Self {
            children_of: match init[9] {
                0 => BoxChildren::new,
                1 => BoxChildren::measured,
                _ => unreachable!(),
            },
            kind: kind.clone(),
            phase: match init[0] {
                0 => Phase::Initialize,
                _ => unreachable!(),
            },
            pending: None,
            geometry: None,
            placement: None,
            repeats: Default::default(),
            axes: [None, None],
            intrinsic_min: None,
            inline_contributions: Vec::new(),
            inline_cursor: init[1] as usize,
            row_dependent_columns: init[2] != 0,
            reviewed_columns: init[3] != 0,
            repeat_columns: init[4] != 0,
            repeated_for_intrinsic: init[5] != 0,
            index: init[6] as usize,
            refs: ChildFragments::default(),
            laid_out: Vec::new(),
            laid_out_held_from: init[7] as usize,
            row_measured: Vec::new(),
            children: ChildList::default(),
            out_of_flow: Vec::new(),
            positioned: Forwarded::default(),
            baselines: Default::default(),
            overflow: LayoutRect::default(),
            scroll_content: None,
            measured_block: init[8] != 0,
            lanes: None,
        }
    }
    fn logical_size(&self) -> [LayoutUnit; 2] {
        let g = self.geometry.as_ref().unwrap();
        [0, 1].map(|a| sum(self.axes[a].as_ref().unwrap().inner, g.edges[a]))
    }
    fn scroll_axes(style: &BoxStyle) -> [bool; 2] {
        scroll_flags(style.writing)
    }
    fn begin_layout(&mut self) {
        let p = self.placement.as_ref().unwrap();
        self.children = ChildList::with_hint(p.items.len() + p.out_of_flow.len());
        self.overflow = border_box(physical_size(
            self.geometry.as_ref().unwrap().writing,
            self.logical_size(),
        ));
        transition(&mut self.phase, &mut self.index, 5, 0, 0, false);
    }
    fn begin_place(&mut self, ctx: &StepContext<'_>) -> Result<(), LayoutRefusal> {
        let style = ctx.tree.style(ctx.node);
        let g = &style.grid_container;
        let explicit = [style.grid.columns.len(), style.grid.rows.len()];
        let mut p = Placement::new(
            [0, 1].map(|a| self.repeats[a].count(explicit[a])),
            g.auto_flow,
            (self.children_of)(ctx.node),
            ctx.tree.children(ctx.node).len(),
            g.track_limit,
        )?;
        let flags = repeat_flags(style);
        p.coverage = [0, 1].map(|a| (flags & (4 << a) != 0).then(BTreeMap::new));
        self.placement = Some(p);
        transition(&mut self.phase, &mut self.index, 2, 0, 0, false);
        Ok(())
    }
    fn begin_axis(
        &mut self,
        ctx: &StepContext<'_>,
        axis: usize,
        retry: Option<LayoutUnit>,
    ) -> Result<(), UnitDiagnostic> {
        let p = self.placement.as_ref().unwrap();
        let g = self.geometry.as_ref().unwrap();
        let basis = retry.or(g.basis[axis]);
        let style = ctx.tree.style(ctx.node);
        let calc = ctx.tree.calc_table();
        let gap = style.gap[axis];
        let input = [
            raw(resolve_length(gap, basis, calc)?.unwrap_or_default()),
            basis.is_some() as i64,
            intrinsic(&self.kind) as i64,
            self.intrinsic_min.is_some() as i64,
            (g.available[axis] == Available::MinContent) as i64,
            gap.reads_basis(calc) as i64,
            axis as i64,
            retry.is_some() as i64,
        ];
        let mut r = [0; 4];
        assert_eq!(k::gd_frame_axis(&input, &mut r).unwrap(), 1);
        let mut sz = AxisSizing::new(
            p.first[axis]..p.end[axis],
            from_word(r[0]),
            basis,
            g.limits[axis],
            r[1] != 0,
            g.align[axis],
        );
        sz.ratio_minimum = g.ratio_minimum[axis];
        sz.fit_range =
            self.repeats[axis].fit_range(style.grid_container.auto_repeat[axis].as_ref());
        sz.cyclic_percentages = r[2] != 0;
        self.axes[axis] = Some(sz);
        if r[3] == 1 {
            self.inline_cursor = 0;
        }
        if r[3] == 2 && !self.row_measured.is_empty() {
            retire_rows(&mut self.row_measured, self.refs.arena.as_ref().unwrap());
        }
        transition(&mut self.phase, &mut self.index, 3, axis, 0, false);
        Ok(())
    }
    fn item(&self, i: usize) -> Item {
        self.placement.as_ref().unwrap().items[i]
    }
    fn range(&self, item: Item, axis: usize) -> core::ops::Range<usize> {
        item.range(axis, self.placement.as_ref().unwrap().first[axis])
    }
    fn child_question(ctx: &StepContext<'_>, node: NodeKey, kind: QuestionKind) -> FrameStep {
        let solver = match k::gd_frame_solve(ctx.tree.style(node).display as u32).unwrap() {
            1 => Solver::Block,
            2 => Solver::Flex,
            3 => Solver::Grid,
            4 => Solver::Table,
            _ => unreachable!(),
        };
        FrameStep::Ask(Question { solver, node, kind })
    }
    fn item_geometry(
        &self,
        ctx: &StepContext<'_>,
        item: Item,
        measure: bool,
    ) -> Result<ItemGeometry, UnitDiagnostic> {
        let g = self.geometry.as_ref().unwrap();
        let area = [0, 1].map(|a| {
            if k::gd_frame_measure(a as u32, measure as u32, 0).unwrap() == 3 {
                return (0, LayoutUnit::ZERO);
            }
            let (start, width) = self.axes[a].as_ref().unwrap().area(self.range(item, a));
            (
                k::gd_frame_area(a as u32, measure as u32, start, g.start[a].raw()).unwrap(),
                width,
            )
        });
        ItemGeometry::new(
            (g, ctx.tree.style(ctx.node)),
            (
                ctx.tree.style(item.node),
                ctx.tree.has_measured_leaf(item.node),
            ),
            area,
            measure,
            ctx.tree.calc_table(),
        )
    }
    fn can_reuse(&self, ctx: &StepContext<'_>, saved: &RowMeasured, g: &ItemGeometry) -> bool {
        let sp = &g.space;
        let mut input = [
            (saved.space.writing == sp.writing) as i64,
            (saved.space.percent_basis[0] == sp.percent_basis[0]) as i64,
            g.fit_inline as i64,
            (saved.fit_offer == Some(sp.available[0])) as i64,
            saved.fit_offer.is_some() as i64,
            (saved.space.available[0] == sp.available[0]) as i64,
            (saved.space.fixed[0] == sp.fixed[0]) as i64,
            (saved.space.fixed[1] == sp.fixed[1]) as i64,
            saved.exact_only as i64,
            sp.fixed[1].is_some() as i64,
            sp.fixed[1].is_some_and(|(_, d)| d.0) as i64,
            -1,
        ];
        let mut result = k::gd_frame_reuse(&input).unwrap();
        if result == 2 {
            let w = self.geometry.as_ref().unwrap().writing;
            input[11] = ctx.arena.with(saved.id, |f| {
                logical_size(w, f.size)[1] == sp.fixed[1].unwrap().0
            }) as i64;
            result = k::gd_frame_reuse(&input).unwrap();
        }
        result == 1
    }
    fn ask(
        &mut self,
        ctx: &StepContext<'_>,
        i: usize,
        g: ItemGeometry,
        measure: bool,
        fit: Option<Available>,
    ) -> FrameStep {
        let node = self.item(i).node;
        let cs = ctx.tree.style(node);
        let d = ctx.tree.deps(node);
        let mut a = [
            g.fit_inline as i64,
            cs.size[0].is_intrinsic_keyword() as i64,
            cs.min_size[0].is_intrinsic_keyword() as i64,
            cs.max_size[0].is_intrinsic_keyword() as i64,
            measure as i64,
            intrinsic(&self.kind) as i64,
            self.row_dependent_columns as i64,
            self.reviewed_columns as i64,
            d.percentage[1] as i64,
            d.calc[1] as i64,
            cs.aspect_ratio.is_some() as i64,
            cs.establishes_columns() as i64,
            cs.is_scroll_container() as i64,
            (cs.writing.mode != WritingMode::HorizontalTb) as i64,
            0,
            0,
            d.available_block as i64,
            (cs.size[1] == LengthValue::Auto) as i64,
            matches!(g.align[1], AlignSelf::Normal | AlignSelf::Stretch) as i64,
            cs.leaf_sizing.is_replaced() as i64,
            g.margin[1][0].is_some() as i64,
            g.margin[1][1].is_some() as i64,
            matches!(self.kind, QuestionKind::Layout(_)) as i64,
            0,
        ];
        let mut r = [0; 3];
        let mut action = k::gd_frame_question(&a, &mut r).unwrap();
        if action == 4 {
            a[14] = 1;
            a[15] = natural_grid_item(ctx.tree, node, cs) as i64;
            action = k::gd_frame_question(&a, &mut r).unwrap();
        }
        let sp = g.space;
        let q = match action {
            1 => {
                self.pending = Some(Pending::FitInline(i, g, measure, sp.available[0]));
                QuestionKind::Intrinsic(IntrinsicInput {
                    writing: sp.writing,
                    epoch: ctx.tree.epoch(node),
                    env: sp.env,
                    percent_basis: sp.percent_basis,
                    definite_block: sp.fixed[1].filter(|x| x.1 .0).map(|x| x.0),
                    ignore_preferred_inline_size: r[0] != 0,
                    ignore_inline_bounds: r[0] != 0,
                })
            }
            2 => {
                self.pending = Some(Pending::Layout(i, g));
                QuestionKind::Layout(sp)
            }
            3 | 5 => {
                self.pending = Some(Pending::Contribution(
                    1,
                    i,
                    (r[1] != 0).then_some(RowMeasureSpec {
                        space: sp,
                        exact_only: r[2] != 0,
                        fit_offer: fit,
                    }),
                ));
                if action == 5 {
                    QuestionKind::Layout(sp)
                } else {
                    QuestionKind::Measure(sp)
                }
            }
            _ => unreachable!(),
        };
        Self::child_question(ctx, node, q)
    }
    fn collect(
        &mut self,
        ctx: &StepContext<'_>,
        axis: usize,
        i: usize,
    ) -> Result<Option<FrameStep>, UnitDiagnostic> {
        let item = self.item(i);
        let node = item.node;
        let span = self.range(item, axis);
        let need = self.axes[axis].as_ref().unwrap().contribution_need(&span);
        if k::gd_frame_measure(
            axis as u32,
            (need != sizing::ContributionNeed::None) as u32,
            0,
        )
        .unwrap()
            == 0
        {
            return Ok(None);
        }
        let parent = self.geometry.as_ref().unwrap();
        let cs = ctx.tree.style(node);
        let ortho = orthogonal(parent.writing, cs.writing);
        let mut input = IntrinsicInput {
            writing: cs.writing,
            epoch: ctx.tree.epoch(node),
            env: parent.env,
            percent_basis: [None, parent.basis[1]],
            definite_block: None,
            ignore_preferred_inline_size: false,
            ignore_inline_bounds: false,
        };
        let collect = k::gd_frame_measure(axis as u32, 1, ortho as u32).unwrap();
        if collect >= 2 {
            let g = self.item_geometry(ctx, item, true)?;
            if collect == 2 {
                input.percent_basis = [parent.basis[1], g.space.percent_basis[1]];
                input.definite_block = g.space.fixed[1].map(|(v, _)| v);
                self.pending = Some(Pending::Contribution(axis, i, None));
                return Ok(Some(Self::child_question(
                    ctx,
                    node,
                    QuestionKind::Intrinsic(input),
                )));
            }
            if let Some(saved) = self.row_measured.get(i).and_then(Option::as_ref) {
                if self.can_reuse(ctx, saved, &g) {
                    self.contribute(ctx, axis, i, FrameAnswer::Layout(saved.id), None)?;
                    return Ok(None);
                }
                ctx.arena.release(self.row_measured[i].take().unwrap().id);
            }
            return Ok(Some(self.ask(ctx, i, g, true, None)));
        }
        while let Some(&(idx, c)) = self.inline_contributions.get(self.inline_cursor) {
            let action = k::gd_frame_cached(
                i as u64,
                idx as u64,
                c.revised.is_some() as u32,
                self.reviewed_columns as u32,
                c.revised
                    .is_some_and(|(pass, _)| pass == self.intrinsic_min.is_some())
                    as u32,
            )
            .unwrap();
            if action == 0 {
                break;
            }
            self.inline_cursor += 1;
            if action == 1 {
                continue;
            }
            let value = if action == 3 {
                c.revised.unwrap().1
            } else {
                c.initial
            };
            self.axes[axis].as_mut().unwrap().contribution(span, value);
            return Ok(None);
        }
        let calc = ctx.tree.calc_table();
        let a = [
            (cs.writing != parent.writing) as i64,
            cs.aspect_ratio.is_some() as i64,
            (cs.leaf_sizing != LeafSizing::Intrinsic) as i64,
            ctx.tree.has_measured_leaf(node) as i64,
            ctx.tree.hints(node).intrinsic_depends_on_block as i64,
            (cs.flex_item_keywords != FlexItemKeywords::default()) as i64,
            cs.size[0].is_intrinsic_keyword() as i64,
            cs.min_size[0].is_intrinsic_keyword() as i64,
            cs.max_size[0].is_intrinsic_keyword() as i64,
            resolve_length(cs.size[0], None, calc)?.is_some() as i64,
            (need == sizing::ContributionNeed::MinOnly) as i64,
            resolve_length(cs.min_size[0], None, calc)?.is_some() as i64,
            content(cs.overflow[0]) as i64,
            ortho as i64,
        ];
        let kind = match k::gd_frame_collect(&a).unwrap() {
            1 => {
                self.contribute(
                    ctx,
                    axis,
                    i,
                    FrameAnswer::Intrinsic(MinMaxSizes::default()),
                    None,
                )?;
                return Ok(None);
            }
            2 => {
                let align = item_alignment(ctx.tree.style(ctx.node), cs, 1).0;
                let row = self.axes[1]
                    .as_ref()
                    .map(|r| r.area(self.range(item, 1)).1)
                    .or(parent.basis[1]);
                let m = logical_sides(
                    parent.writing,
                    sides(
                        resolve_lengths(cs.margin, [None; 4], calc)?.map(Option::unwrap_or_default),
                    ),
                )[1];
                let mut r = [0; 2];
                assert_eq!(
                    k::gd_frame_orthogonal(
                        &[
                            optional(row),
                            raw(m[0]),
                            raw(m[1]),
                            matches!(align, AlignSelf::Normal | AlignSelf::Stretch) as i64,
                            (cs.size[0] == LengthValue::Auto) as i64,
                            self.axes[1].is_some() as i64
                        ],
                        &mut r
                    )
                    .unwrap(),
                    1
                );
                let avail = unpack(r[0]);
                QuestionKind::Measure(ConstraintSpace {
                    available: [
                        avail.map_or(Available::MaxContent, Available::Definite),
                        Available::MaxContent,
                    ],
                    fixed: [
                        avail.filter(|_| r[1] != 0).map(|v| (v, Definite(true))),
                        None,
                    ],
                    percent_basis: [row, None],
                    new_formatting_context: true,
                    writing: cs.writing,
                    env: parent.env,
                    ..Default::default()
                })
            }
            3 => QuestionKind::Intrinsic(input),
            _ => unreachable!(),
        };
        self.pending = Some(Pending::Contribution(axis, i, None));
        Ok(Some(Self::child_question(ctx, node, kind)))
    }

    fn contribute(
        &mut self,
        ctx: &StepContext<'_>,
        axis: usize,
        i: usize,
        answer: FrameAnswer,
        saved: Option<RowMeasureSpec>,
    ) -> Result<(), UnitDiagnostic> {
        let item = self.item(i);
        let g = self.geometry.as_ref().unwrap();
        let cs = ctx.tree.style(item.node);
        let calc = ctx.tree.calc_table();
        let basis = if axis == 0 {
            None
        } else {
            Some(self.axes[0].as_ref().unwrap().area(self.range(item, 0)).1)
        };
        let m = logical_edges(
            g.writing,
            resolve_lengths(cs.margin, [basis; 4], calc)?.map(Option::unwrap_or_default),
        )[axis];
        let (min, max, baselines) = match answer {
            FrameAnswer::Intrinsic(sizes) => (sizes.min_content, sizes.max_content, None),
            FrameAnswer::Layout(id) => {
                let (proved, empty, scroll, size, lines) = ctx.arena.with(id, |f| {
                    (
                        f.proof != HeightProof::Unproved,
                        f.out_of_flow.is_empty(),
                        f.scroll.is_some(),
                        f.size,
                        f.baselines,
                    )
                });
                let mask = k::gd_frame_keep(
                    self.measured_block as u32,
                    proved as u32,
                    empty as u32,
                    scroll as u32,
                    non_scrolling_overflow(cs) as u32,
                    saved.is_some() as u32,
                )
                .unwrap();
                self.measured_block = mask & 1 != 0;
                if mask & 2 != 0 {
                    let spec = saved.unwrap();
                    let count = self.placement.as_ref().unwrap().items.len();
                    let (slot, retain) = request_slot(2, i, count, &mut self.row_measured, false);
                    self.row_measured.resize_with(count, || None);
                    if retain {
                        ctx.arena.retain(id);
                    }
                    self.row_measured[slot] = Some(RowMeasured {
                        id,
                        space: spec.space,
                        exact_only: spec.exact_only,
                        fit_offer: spec.fit_offer,
                    });
                }
                let v = logical_size(g.writing, size)[axis];
                (v, v, Some(lines))
            }
        };
        let axes =
            k::gd_frame_axes(g.writing.mode as u32, cs.writing.mode as u32, axis as u32).unwrap();
        let ortho = axes & 2 != 0;
        let ca = (axes & 1) as usize;
        let bounds =
            cs.min_size[ca].is_intrinsic_keyword() || cs.max_size[ca].is_intrinsic_keyword();
        let preferred = resolve_length(cs.size[ca], None, calc)?;
        let authored = resolve_length(cs.min_size[ca], None, calc)?;
        let maximum = resolve_length(cs.max_size[ca], None, calc)?;
        let padding = sides(resolve_nonneg_edges(&cs.padding, basis, calc)?);
        let inset = logical_sides(cs.writing, cs.padding_edge_inset());
        let pad = logical_sides(cs.writing, padding);
        let edges = [0, 1].map(|a| {
            inset[a]
                .into_iter()
                .chain(pad[a])
                .fold(LayoutUnit::ZERO, sum)
        });
        let mut transfer = None;
        if k::gd_frame_transfer(
            axis as u32,
            ortho as u32,
            preferred.is_some() as u32,
            bounds as u32,
        )
        .unwrap()
            != 0
        {
            if let Some(ratio) = AspectRatio::preferred(cs.aspect_ratio)? {
                if let Some(h) = resolve_length(cs.min_size[1], None, calc)? {
                    transfer = Some(cs.transfer_sized(ratio, h, 1, edges));
                }
            }
        }
        let minimum = unpack(
            k::gd_frame_minimum(&[optional(authored), optional(maximum), optional(transfer)])
                .unwrap(),
        );
        let border = |u| cs.specified_border_size(u, ca, edges[ca]);
        let span = self.range(item, axis);
        let horizontal = axis == (axes >> 2) as usize;
        let align = item_alignment(ctx.tree.style(ctx.node), cs, axis).0;
        let btag = match align {
            AlignSelf::LastBaseline => 2,
            AlignSelf::Baseline => 1,
            _ => 0,
        };
        let lines = baselines.unwrap_or_default();
        let a = [
            axis as i64,
            ortho as i64,
            optional(g.basis[1]),
            raw(m[0]),
            raw(m[1]),
            raw(min),
            raw(max),
            raw(minimum.map_or(edges[ca], border)),
            optional(maximum.map(border)),
            optional(preferred.map(border)),
            bounds as i64,
            content(cs.overflow[ca]) as i64,
            (cs.min_size[ca] == LengthValue::Auto) as i64,
            (ca == 0 && cs.min_size[0].is_intrinsic_keyword()) as i64,
            minimum.is_some() as i64,
            raw(authored.map_or(edges[ca], border)),
            span.len() as i64,
            horizontal as i64,
            baselines.is_some() as i64,
            btag,
            logical_edges(g.writing, cs.margin)[axis].contains(&LengthValue::Auto) as i64,
            cyclic_baseline(cs, lines, btag == 2, calc) as i64,
            scroll_flags(g.writing)[1] as i64,
            0,
            self.reviewed_columns as i64,
            row_dependent_ratio(cs) as i64,
        ];
        let mut r = [0; 14];
        let action = k::gd_frame_contribution(&a, &mut r).unwrap();
        let baseline = if action == 1 {
            None
        } else {
            let last = r[13] != 0;
            let end = r[12] != 0;
            let distances = [r[7], r[8]].map(|v| {
                let size = from_word(v);
                let offset = if action == 2 {
                    lines.horizontal(g.writing.mode, cs.writing.mode, size, last)
                } else {
                    lines.for_alignment(last).unwrap_or(size)
                };
                LayoutUnit::from_raw(
                    k::gd_frame_distance(
                        size.raw(),
                        offset.raw(),
                        m[usize::from(end)].raw(),
                        last as u32,
                    )
                    .unwrap(),
                )
            });
            Some((end, distances))
        };
        let c = Contribution {
            baseline,
            specified_size: r[0] != 0,
            cap_automatic_minimum: r[1] != 0,
            minimum: from_word(r[2]),
            authored_minimum: from_word(r[3]),
            explicit_minimum: from_word(r[4]),
            min_content: from_word(r[5]),
            max_content: from_word(r[6]),
            ..Default::default()
        };
        if r[9] != 0 {
            let (slot, _) = request_slot(
                1,
                i,
                self.placement.as_ref().unwrap().items.len(),
                &mut self.inline_contributions,
                false,
            );
            assert_eq!(slot, self.inline_contributions.len());
            self.inline_contributions.push((
                i,
                InlineContribution {
                    initial: c,
                    revised: None,
                },
            ));
            self.row_dependent_columns |= r[10] != 0;
        }
        self.axes[axis].as_mut().unwrap().contribution(span, c);
        Ok(())
    }
    fn revise(&mut self, ctx: &StepContext<'_>, slot: usize) -> Result<(), UnitDiagnostic> {
        let item = self.item(self.inline_contributions[slot].0);
        let cs = ctx.tree.style(item.node);
        let calc = ctx.tree.calc_table();
        let ratio = AspectRatio::preferred(cs.aspect_ratio)?.unwrap();
        let area = self.item_geometry(ctx, item, false)?;
        let basis = area.space.percent_basis[0];
        let e = box_edges(cs, basis, calc)?;
        let Some(block) = area.ratio_block_size(cs, e[1], calc)? else {
            return Ok(());
        };
        let mut v = [0; 3];
        assert_eq!(
            k::gd_frame_ratio(
                &[
                    raw(block),
                    (cs.ratio_box_sizing() == BoxSizing::ContentBox) as i64,
                    raw(e[0]),
                    raw(e[1]),
                    raw(cs.gutter_extent(0)),
                    raw(cs.gutter_extent(1))
                ],
                &mut v
            )
            .unwrap(),
            1
        );
        let inline = sum(
            ratio.transfer(from_word(v[1]), !cs.writing.mode.is_vertical()),
            from_word(v[0]),
        );
        let w = self.geometry.as_ref().unwrap().writing;
        let m = logical_edges(
            w,
            resolve_lengths(cs.margin, [None; 4], calc)?.map(Option::unwrap_or_default),
        )[0];
        let min = clamp_stretch(cs, 0, inline, basis, basis, calc)?;
        let entry = &mut self.inline_contributions[slot].1;
        let mut c = entry.initial;
        let a = [
            raw(min),
            raw(m[0]),
            raw(m[1]),
            c.cap_automatic_minimum as i64,
            raw(c.min_content),
            raw(c.max_content),
            raw(c.minimum),
        ];
        if k::gd_frame_revision(&a, &mut v).unwrap() == 2 {
            c.min_content = from_word(v[0]);
            c.max_content = c.min_content;
            c.minimum = from_word(v[1]);
            if c.baseline.is_some() {
                let size = from_word(v[2]);
                c.baseline = area
                    .baseline(w, 0, size, Baselines::default())
                    .map(|(b, end)| {
                        let d = LayoutUnit::from_raw(
                            k::gd_frame_distance(
                                size.raw(),
                                b.raw(),
                                m[usize::from(end)].raw(),
                                end as u32,
                            )
                            .unwrap(),
                        );
                        (end, [d; 2])
                    });
            }
            entry.revised = Some((self.intrinsic_min.is_some(), c));
            self.repeat_columns = true;
        }
        Ok(())
    }
    fn offer(&mut self, ctx: &StepContext<'_>) -> Result<Option<FrameAnswer>, UnitDiagnostic> {
        let g = self.geometry.as_ref().unwrap();
        let inner = self.axes[0].as_ref().unwrap().inner;
        let v = LayoutUnit::from_raw(
            k::gd_frame_offer(inner.raw(), g.edges[0].raw(), optional(self.intrinsic_min)).unwrap(),
        );
        let pass = k::gd_frame_pass(
            self.intrinsic_min.is_some() as u32,
            intrinsic(&self.kind) as u32,
        )
        .unwrap();
        if pass != 0 {
            let min_content = self.intrinsic_min.unwrap();
            let sizes = MinMaxSizes {
                min_content,
                max_content: v,
            };
            let result = match &self.kind {
                QuestionKind::Intrinsic(input) if pass == 2 => apply_container_inline_keywords(
                    ctx.tree.style(ctx.node),
                    input,
                    sizes,
                    g.limits[0],
                    g.edges[0],
                ),
                _ => sizes,
            };
            return Ok(Some(FrameAnswer::Intrinsic(result)));
        }
        self.intrinsic_min = Some(v);
        self.reviewed_columns = false;
        self.repeat_columns = false;
        self.begin_axis(ctx, 0, None)?;
        Ok(None)
    }
    fn axis_done(
        &mut self,
        ctx: &StepContext<'_>,
        axis: usize,
    ) -> Result<Option<FrameAnswer>, UnitDiagnostic> {
        let style = ctx.tree.style(ctx.node);
        let g = self.geometry.as_mut().unwrap();
        let sz = self.axes[axis].as_ref().unwrap();
        let inner = sz.inner;
        let a = [
            axis as i64,
            intrinsic(&self.kind) as i64,
            self.repeated_for_intrinsic as i64,
            style.grid_container.auto_repeat[0].is_some() as i64,
            g.basis[0].is_some() as i64,
            style.size[0].is_intrinsic_keyword() as i64,
            sz.needs_definite_pass() as i64,
            self.row_dependent_columns as i64,
            self.reviewed_columns as i64,
            g.basis[1].is_some() as i64,
        ];
        match k::gd_frame_finish_axis(&a).unwrap() {
            1 => {
                self.repeated_for_intrinsic = true;
                g.basis[0] = Some(inner);
                self.repeats[0] = RepeatPlan::default();
                self.inline_contributions.clear();
                self.inline_cursor = 0;
                self.axes = [None, None];
                self.placement = None;
                transition(&mut self.phase, &mut self.index, 1, 0, 0, false);
            }
            2 => self.begin_axis(ctx, axis, Some(inner))?,
            3 => return self.offer(ctx),
            4 => {
                g.set_ratio_size(style, 1, inner);
                self.begin_axis(ctx, 1, None)?;
            }
            5 => self.begin_axis(ctx, 1, None)?,
            6 => {
                transition(&mut self.phase, &mut self.index, 4, 0, 0, false);
            }
            7 => self.begin_layout(),
            _ => unreachable!(),
        }
        Ok(None)
    }
    fn record(
        &mut self,
        ctx: &StepContext<'_>,
        i: usize,
        mut g: ItemGeometry,
        id: FragmentId,
        owned: bool,
    ) {
        let w = self.geometry.as_ref().unwrap().writing;
        let item = self.item(i);
        let (size, lines) = ctx
            .arena
            .with(id, |f| (logical_size(w, f.size), f.baselines));
        let axis = (k::gd_frame_axes(w.mode as u32, w.mode as u32, 0).unwrap() >> 2) as usize;
        let align = g.align[axis];
        if matches!(align, AlignSelf::Baseline | AlignSelf::LastBaseline) {
            let cyclic = cyclic_baseline(
                ctx.tree.style(item.node),
                lines,
                align == AlignSelf::LastBaseline,
                ctx.tree.calc_table(),
            );
            let flex = self.axes[axis]
                .as_ref()
                .unwrap()
                .intrinsic_or_flexible(&self.range(item, axis));
            match k::gd_frame_align(
                align as u32,
                cyclic as u32,
                flex as u32,
                scroll_flags(w)[1] as u32,
            )
            .unwrap()
            {
                1 => {
                    g.align[axis] = AlignSelf::Start;
                    g.safe[axis] = true;
                }
                2 => {
                    g.align[axis] = AlignSelf::End;
                    g.safe[axis] = true;
                }
                _ => {}
            }
        }
        for (a, sz) in size.into_iter().enumerate() {
            if let Some((b, end)) = g.baseline(w, a, sz, lines) {
                let range = self.range(item, a);
                let key = k::gd_frame_baseline_key(range.start as u64, range.end as u64, end as u32)
                    .unwrap() as usize;
                let map = if end {
                    &mut self.baselines.shared_last[a]
                } else {
                    &mut self.baselines.shared[a]
                };
                let old = map.get(&key);
                let distance = k::gd_frame_record(&[
                    end as i64,
                    raw(sz),
                    raw(b),
                    raw(g.margin[a][usize::from(end)].unwrap_or_default()),
                    old.is_some() as i64,
                    old.unwrap_or_default(),
                ])
                .unwrap();
                map.insert(key, distance);
            }
        }
        let (slot, retain) = request_slot(
            0,
            i,
            self.placement.as_ref().unwrap().items.len(),
            &mut self.laid_out,
            owned,
        );
        assert_eq!(slot, self.laid_out.len());
        if retain {
            ctx.arena.retain(id);
        }
        self.laid_out.push(LaidOutItem { id, geometry: g });
    }
    fn place_fragment_with(
        &mut self,
        ctx: &StepContext<'_>,
        id: FragmentId,
        offset: LayoutPoint,
        overflow: LayoutRect,
        size: LayoutSize,
        forward: bool,
        flow: bool,
        owned: bool,
    ) {
        let action = k::gd_frame_fragment(
            self.scroll_content.is_some() as u32,
            flow as u32,
            owned as u32,
            forward as u32,
        )
        .unwrap();
        match action & 3 {
            0 => self.overflow = union(self.overflow, overflow, offset),
            op => {
                let cs = ctx.tree.style(ctx.node);
                let port = cs.scrollport(physical_size(cs.writing, self.logical_size()));
                let sc = self.scroll_content.as_mut().unwrap();
                if op == 1 {
                    sc.include_in_flow(overflow, offset, port, Self::scroll_axes(cs));
                } else {
                    sc.include_positioned(overflow, offset, size, port, Self::scroll_axes(cs));
                }
            }
        }
        let child = PlacedChild {
            offset,
            fragment: id,
        };
        if action & 4 != 0 {
            self.children.push_retained(ctx.arena, child);
        } else {
            self.children.push(ctx.arena, child);
        }
        if action & 8 != 0 {
            transition(&mut self.phase, &mut self.index, 7, 0, 0, flow);
        }
    }
    fn advance(&mut self, ctx: &mut StepContext<'_>, budget: &mut Budget) -> FrameStep {
        macro_rules! checked {
            ($expr:expr) => {
                match $expr {
                    Ok(v) => v,
                    Err(e) => return e.into(),
                }
            };
        }
        loop {
            let held = if matches!(self.phase, Phase::Release) {
                self.refs.retained.len()
            } else {
                0
            };
            let facts = phase_words(self, budget, held);
            let mut credit = [budget.remaining, budget.spent];
            let action = k::gd_frame_charge(&facts, &mut credit).unwrap();
            [budget.remaining, budget.spent] = credit;
            match action {
                1 => return FrameStep::Continue,
                2 => {
                    self.refs.arena = Some(ctx.arena.clone());
                    let cs = ctx.tree.style(ctx.node);
                    let flags = repeat_flags(cs);
                    self.scroll_content = (flags & 1 != 0).then(ScrollContent::default);
                    self.geometry = Some(checked!(BoxGeometry::new(
                        cs,
                        &self.kind,
                        ctx.tree.calc_table()
                    )));
                    if flags & 2 != 0 {
                        transition(&mut self.phase, &mut self.index, 1, 0, 0, false);
                    } else if let Err(e) = self.begin_place(ctx) {
                        return FrameStep::Refuse(e);
                    }
                }
                3 => {
                    let Phase::PrepareRepeat(a) = self.phase else {
                        unreachable!()
                    };
                    let done = match self.repeats[a].step(
                        ctx.tree.style(ctx.node),
                        a,
                        self.geometry.as_ref().unwrap(),
                        ctx.tree.calc_table(),
                    ) {
                        Ok(d) => d,
                        Err(e) => return FrameStep::Refuse(e),
                    };
                    match k::gd_frame_repeat(a as u32, done as u32).unwrap() {
                        1 => transition(&mut self.phase, &mut self.index, 1, 1, 0, false),
                        2 => {
                            if let Err(e) = self.begin_place(ctx) {
                                return FrameStep::Refuse(e);
                            }
                        }
                        _ => {}
                    }
                }
                4 => match self.placement.as_mut().unwrap().step(ctx) {
                    Ok(true) => checked!(self.begin_axis(ctx, 0, None)),
                    Ok(false) => {}
                    Err(e) => return FrameStep::Refuse(e),
                },
                5 => {
                    let Phase::Size(a) = self.phase else {
                        unreachable!()
                    };
                    let p = self.placement.as_ref().unwrap();
                    let status = self.axes[a].as_mut().unwrap().step(
                        ctx,
                        a,
                        p.items.len(),
                        &self.repeats[a],
                        p.coverage[a].as_ref(),
                        #[cfg(debug_assertions)]
                        budget,
                    );
                    match status {
                        Progress::Continue => {}
                        Progress::Refused(e) => return FrameStep::Refuse(e),
                        Progress::Collect(i) => {
                            if let Some(q) = checked!(self.collect(ctx, a, i)) {
                                return q;
                            }
                        }
                        Progress::Done => {
                            if let Some(answer) = checked!(self.axis_done(ctx, a)) {
                                return FrameStep::Finish(answer);
                            }
                        }
                    }
                }
                6 => {
                    #[cfg(debug_assertions)]
                    {
                        budget.layout_work.grid_ratio_items += 1;
                    }
                    let slot = self.index;
                    transition(
                        &mut self.phase,
                        &mut self.index,
                        11,
                        0,
                        self.inline_contributions.len(),
                        false,
                    );
                    let node = self.item(self.inline_contributions[slot].0).node;
                    let cs = ctx.tree.style(node);
                    let ortho = orthogonal(self.geometry.as_ref().unwrap().writing, cs.writing);
                    match k::gd_frame_review(ortho as u32, row_dependent_ratio(cs) as u32).unwrap()
                    {
                        0 => {}
                        1 => self.repeat_columns = true,
                        2 => checked!(self.revise(ctx, slot)),
                        _ => unreachable!(),
                    }
                }
                7 | 8 | 9 => {
                    transition(&mut self.phase, &mut self.index, 12, 0, 0, false);
                    self.reviewed_columns = true;
                    if action == 7 {
                        let w = self.geometry.as_ref().unwrap().writing;
                        let items = &self.placement.as_ref().unwrap().items;
                        self.inline_contributions.retain(|&(i, _)| {
                            !orthogonal(w, ctx.tree.style(items[i].node).writing)
                        });
                        checked!(self.begin_axis(ctx, 0, None));
                    } else if action == 8 {
                        if let Some(answer) = checked!(self.offer(ctx)) {
                            return FrameStep::Finish(answer);
                        }
                    } else {
                        self.begin_layout();
                    }
                }
                10 => {
                    let i = self.index;
                    let g = checked!(self.item_geometry(ctx, self.item(i), false));
                    transition(
                        &mut self.phase,
                        &mut self.index,
                        11,
                        0,
                        self.placement.as_ref().unwrap().items.len(),
                        false,
                    );
                    if let Some(saved) = self.row_measured.get_mut(i).and_then(Option::take) {
                        if self.can_reuse(ctx, &saved, &g) {
                            self.record(ctx, i, g, saved.id, true);
                            continue;
                        }
                        ctx.arena.release(saved.id);
                    }
                    return self.ask(ctx, i, g, false, None);
                }
                11 => {
                    transition(&mut self.phase, &mut self.index, 6, 0, 0, false);
                }
                12 => {
                    checked!(self.place_child(ctx, self.index));
                    transition(
                        &mut self.phase,
                        &mut self.index,
                        11,
                        0,
                        self.laid_out.len(),
                        false,
                    );
                }
                13 | 14 => {
                    transition(
                        &mut self.phase,
                        &mut self.index,
                        8,
                        usize::from(action == 13),
                        0,
                        false,
                    );
                }
                15 => {
                    let Phase::Forward(i, flow) = self.phase else {
                        unreachable!()
                    };
                    let child = self.children.get(self.children.len() - 1).unwrap();
                    let (entry, n) = ctx.arena.with(child.fragment, |f| {
                        (
                            f.out_of_flow[i].forwarded(child.offset, f, ctx.tree),
                            f.out_of_flow.len(),
                        )
                    });
                    self.positioned.push_back(entry);
                    transition(&mut self.phase, &mut self.index, 13, i, n, flow);
                }
                16 => {
                    if let Some(q) = checked!(self.position_next(ctx)) {
                        return q;
                    }
                }
                17 | 19 => {
                    if action == 17 {
                        self.publish(ctx);
                        if k::gd_frame_after_publish(self.refs.retained.is_empty() as u32).unwrap()
                            == 18
                        {
                            continue;
                        }
                    }
                    return FrameStep::Finish(FrameAnswer::Layout(self.refs.root.take().unwrap()));
                }
                18 => ctx.arena.release(self.refs.retained.pop().unwrap()),
                21..=25 => {
                    let answer = ctx
                        .child
                        .expect("grid child answer expected")
                        .expect("grid child solver refused its question");
                    match (action, self.pending.take().unwrap(), answer) {
                        (21, Pending::Contribution(a, i, saved), answer) => {
                            checked!(self.contribute(ctx, a, i, answer, saved))
                        }
                        (
                            22,
                            Pending::FitInline(i, mut g, measure, offer),
                            FrameAnswer::Intrinsic(sizes),
                        ) => {
                            let Available::Definite(avail) = offer else {
                                unreachable!()
                            };
                            let cs = ctx.tree.style(self.item(i).node);
                            let width = checked!(resolve_fit_inline_width(
                                cs,
                                avail,
                                g.space.percent_basis[0],
                                sizes,
                                ctx.tree.calc_table()
                            ));
                            g.space.available[0] = Available::Definite(width);
                            g.space.fixed[0] = Some((width, Definite(true)));
                            g.fit_inline = false;
                            return self.ask(ctx, i, g, measure, Some(offer));
                        }
                        (23, Pending::Layout(i, g), FrameAnswer::Layout(id)) => {
                            self.record(ctx, i, g, id, false)
                        }
                        (
                            24,
                            Pending::PositionedIntrinsic(mut p),
                            FrameAnswer::Intrinsic(sizes),
                        ) => {
                            p.shrink(sizes);
                            return self.ask_positioned(ctx, p);
                        }
                        (25, Pending::PositionedLayout(p), FrameAnswer::Layout(id)) => {
                            let (size, ov, children) = ctx.arena.with(id, |f| {
                                (
                                    f.size,
                                    f.overflow_for_parent(ctx.tree.style(f.node)),
                                    !f.out_of_flow.is_empty(),
                                )
                            });
                            self.place_fragment_with(
                                ctx,
                                id,
                                p.offset(size),
                                ov,
                                size,
                                children,
                                false,
                                false,
                            );
                        }
                        _ => panic!("unexpected grid child answer"),
                    }
                }
                _ => unreachable!(),
            }
        }
    }
}
impl SolverFrame for GridFrame {
    fn prepare_for_pool(&mut self) -> bool {
        simple_inline::support::prepare_grid_frame_for_pool(self)
    }
    fn recycle(&mut self, _node: NodeKey, kind: &QuestionKind) -> bool {
        simple_inline::support::recycle_grid_frame(self, kind)
    }
    fn allows_cold_inline_dispatch(&self) -> bool {
        k::gd_frame_allows_cold_inline_dispatch().unwrap() != 0
    }
    fn try_answer_cold_inline(
        &self,
        kind: &QuestionKind,
        ctx: &StepContext<'_>,
        cold: &mut ColdContext<'_>,
        budget: &mut Budget,
    ) -> Option<Result<FrameAnswer, LayoutRefusal>> {
        simple_inline::try_answer_cold_grid(kind, ctx, cold, budget)
    }
    fn finished_children(&self, kept: CompletedChildren<'_>) {
        if k::gd_frame_finished_children(
            self.lanes.is_some() as u32,
            self.lanes.as_ref().is_some_and(|f| f.can_bookmark()) as u32,
        )
        .unwrap()
            != 0
        {
            kept.keep();
        }
    }
    fn step(&mut self, ctx: &mut StepContext<'_>, budget: &mut Budget) -> FrameStep {
        let initial = matches!(self.phase, Phase::Initialize);
        let lanes = initial && ctx.tree.style(ctx.node).display.is_grid_lanes();
        if k::gd_frame_lanes(self.lanes.is_some() as u32, initial as u32, lanes as u32).unwrap()
            != 0
        {
            let f = self.lanes.get_or_insert_with(|| {
                Box::new(lanes::LanesFrame::new(self.kind.clone(), self.children_of))
            });
            return f.step(ctx, budget);
        }
        #[cfg(debug_assertions)]
        let before = self.scroll_content.map_or(0, ScrollContent::visits);
        let step = self.advance(ctx, budget);
        #[cfg(debug_assertions)]
        {
            budget.layout_work.scroll_rectangles +=
                self.scroll_content.map_or(0, ScrollContent::visits) - before;
        }
        step
    }
}
fn phase_words(f: &GridFrame, budget: &Budget, held: usize) -> [i64; 12] {
    let phase = match f.phase {
        Phase::Initialize => 0,
        Phase::PrepareRepeat(_) => 1,
        Phase::Place => 2,
        Phase::Size(_) => 3,
        Phase::ReviewInline => 4,
        Phase::Layout => 5,
        Phase::Position => 6,
        Phase::Forward(_, _) => 7,
        Phase::OutOfFlow => 8,
        Phase::Publish => 9,
        Phase::Release => 10,
    };
    let pending = match &f.pending {
        None => 0,
        Some(Pending::Contribution(..)) => 1,
        Some(Pending::FitInline(..)) => 2,
        Some(Pending::Layout(..)) => 3,
        Some(Pending::PositionedIntrinsic(_)) => 4,
        Some(Pending::PositionedLayout(_)) => 5,
    };
    let (count, oof) = f
        .placement
        .as_ref()
        .map_or((0, 0), |p| (p.items.len(), p.out_of_flow.len()));
    [
        phase,
        pending,
        budget.remaining as i64,
        f.index as i64,
        f.inline_contributions.len() as i64,
        f.repeat_columns as i64,
        matches!(f.kind, QuestionKind::Intrinsic(_)) as i64,
        count as i64,
        f.laid_out.len() as i64,
        oof as i64,
        f.positioned.len() as i64,
        held as i64,
    ]
}

use crate::geometry::*;
use crate::simple_inline::support::{solve_empty_grid_item, solve_leaf_grid_item};
use crate::tracks::{Breadth, Track};
use exact_layout::*;
use gd_native::patch::ffi as k;

#[derive(Clone, Copy)]
pub(super) struct ItemCell {
    pub(super) row_start: usize,
    pub(super) row_end: usize,
    pub(super) col_start: usize,
    pub(super) col_end: usize,
}
pub(super) struct PatchEnv<'a, 'b> {
    pub(super) ctx: &'a StepContext<'b>,
    pub(super) s: &'a BoxStyle,
    pub(super) geom: &'a BoxGeometry,
    pub(super) cols: &'a [Track],
    pub(super) calc: &'a CalcTable,
    pub(super) pf: FragmentId,
    pub(super) allow_block: bool,
    pub(super) allow_flex: bool,
    pub(super) allow_leaf: bool,
    pub(super) rec_obs: bool,
}
pub(super) fn rect_fits_in_box(ov: LayoutRect, off: LayoutPoint, size: LayoutSize) -> bool {
    k::gd_patch_contains(&rect_input(ov, off, size)).unwrap() != 0
}
fn solver_for(d: Display) -> Solver {
    match k::gd_patch_solver(d as u32).unwrap() {
        1 => Solver::Block,
        2 => Solver::Flex,
        3 => Solver::Grid,
        _ => unreachable!(),
    }
}
pub(super) fn recovered(
    parent: &BoxStyle,
    cs: &BoxStyle,
    sp: &ConstraintSpace,
    col: Option<LayoutUnit>,
    calc: &CalcTable,
) -> Option<LayoutUnit> {
    i32::try_from(k::gd_patch_recover(&recover_input(parent, cs, sp, col, calc)).unwrap())
        .ok()
        .map(LayoutUnit::from_raw)
}
type Prebuilt = (FragmentId, ConstraintSpace, u64);
type Final = (
    FragmentId,
    LayoutSize,
    LayoutRect,
    Baselines,
    LayoutPoint,
    u64,
    bool,
);
struct Hold<'a>(&'a FragmentArena, Option<FragmentId>);
impl Drop for Hold<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.1.take() {
            self.0.release(id);
        }
    }
}
struct Answer<'a> {
    hold: Hold<'a>,
    size: LayoutSize,
    ov: LayoutRect,
    bl: Baselines,
    run: u64,
    reused: bool,
}
impl PatchEnv<'_, '_> {
    pub(super) fn col_area_x(&self, c0: usize, c1: usize) -> (i64, LayoutUnit) {
        let last = &self.cols[c1 - 1];
        let mut dst = [0; 2];
        assert_eq!(
            k::gd_patch_area(
                self.cols[c0].start,
                last.start,
                raw(last.base),
                raw(self.geom.start[0]),
                &mut dst
            )
            .unwrap(),
            1
        );
        (dst[0], LayoutUnit::from_raw(dst[1] as i32))
    }
    pub(super) fn item_eligible(&self, ch: NodeKey, info: &NodeInfo<'_>) -> Option<(bool, bool)> {
        match k::gd_patch_eligible(&self.eligible_input(ch, info)).unwrap() {
            1 => Some((true, false)),
            2 => Some((false, true)),
            3 => Some((false, false)),
            _ => None,
        }
    }
    fn offset(
        &self,
        cs: &BoxStyle,
        g: &ItemGeometry,
        sz: LayoutSize,
    ) -> Option<(LayoutPoint, i64)> {
        let dx = g.offset(0, sz.width);
        let dy = g.offset(1, sz.height);
        let d = if k::gd_patch_relative(
            cs.position as u32,
            (cs.inset == [LengthValue::Auto; 4]) as u32,
        )
        .unwrap()
            != 0
        {
            relative_offset(cs.inset, g.size.map(Some), Writing::default(), self.calc).ok()?
        } else {
            LayoutPoint::default()
        };
        let shift =
            |o, v: LayoutUnit| LayoutUnit::from_raw(k::gd_patch_offset(o, v.raw()).unwrap());
        Some((
            LayoutPoint {
                x: shift(dx, d.x),
                y: shift(dy, d.y),
            },
            dy,
        ))
    }
    pub(super) fn expected_offset(
        &self,
        cs: &BoxStyle,
        leaf: bool,
        area: [(i64, LayoutUnit); 2],
        sz: LayoutSize,
    ) -> Option<(LayoutPoint, i64)> {
        let g = ItemGeometry::new((self.geom, self.s), (cs, leaf), area, false, self.calc).ok()?;
        self.offset(cs, &g, sz)
    }
    pub(super) fn recover_col_w(&self, ch: NodeKey, sp: &ConstraintSpace) -> Option<LayoutUnit> {
        recovered(self.s, self.ctx.tree.style(ch), sp, None, self.calc)
    }
    pub(super) fn recover_row_h(
        &self,
        ch: NodeKey,
        sp: &ConstraintSpace,
        w: LayoutUnit,
    ) -> Option<LayoutUnit> {
        recovered(self.s, self.ctx.tree.style(ch), sp, Some(w), self.calc)
    }
    pub(super) fn recover_row_y(
        &self,
        cs: &BoxStyle,
        leaf: bool,
        w: LayoutUnit,
        h: LayoutUnit,
        p: PlacedChild,
        sz: LayoutSize,
    ) -> Option<i64> {
        let (z, _) = self.expected_offset(cs, leaf, [(0, w), (0, h)], sz)?;
        Some(k::gd_patch_y(p.offset.y.raw(), z.y.raw()).unwrap())
    }
    fn dispatch(
        &self,
        idx: usize,
        ch: NodeKey,
        info: &NodeInfo<'_>,
        kids: bool,
        leaf: bool,
        g: &mut ItemGeometry,
        old: FragmentId,
        mut pb: Hold<'_>,
        prior: Option<Prebuilt>,
        measure: bool,
        cold: &mut ColdContext<'_>,
        budget: &mut Budget,
    ) -> Option<Answer<'_>> {
        let cs = info.style;
        let arena = self.ctx.arena;
        let tree = self.ctx.tree;
        let solver = solver_for(cs.display);
        let mut a = [0i64; 16];
        a[1] = measure as i64;
        a[2] = match (kids, leaf) {
            (true, _) => 1,
            (_, true) => 2,
            _ => 3,
        };
        a[3] = cold.has_patched(ch) as i64;
        a[4] = g.fit_inline as i64;
        if let Some((id, space, _)) = prior {
            let h = arena.with(id, |f| f.size.height);
            a[5..13].copy_from_slice(&[
                1,
                (space.percent_basis[0] == g.space.percent_basis[0]) as i64,
                (space.available[0] == g.space.available[0]) as i64,
                (space.fixed[0] == g.space.fixed[0]) as i64,
                g.space.fixed[1].is_some() as i64,
                natural_grid_item(tree, ch, cs) as i64,
                g.space.fixed[1].is_some_and(|(_, d)| d.0) as i64,
                g.space.fixed[1].is_some_and(|(v, _)| v == h) as i64,
            ]);
        }
        let mut out = Answer {
            hold: Hold(arena, None),
            size: LayoutSize::default(),
            ov: LayoutRect::default(),
            bl: Baselines::default(),
            run: 0,
            reused: false,
        };
        let mut pad = LayoutSides::default();
        let mut proof = HeightProof::Unproved;
        let mut empty = None;
        loop {
            let op = k::gd_patch_finalize(&a).unwrap();
            if op != 1 {
                if let Some(id) = pb.1.take() {
                    arena.release(id);
                }
            }
            a[0] = op.into();
            match op {
                1 => {
                    out.hold.1 = pb.1.take();
                    out.run = prior?.2;
                }
                2 => {
                    out.hold.1 = arena.reuse_child_if_matches(
                        self.pf, idx, ch, info.epoch, &g.space, info.deps, info.hints,
                    );
                    out.reused = out.hold.1.is_some();
                }
                3 => {
                    out.hold.1 = cold.lookup_cached(
                        arena, ch, solver, &g.space, info.deps, info.hints, info.epoch,
                    )
                }
                4 => {
                    let ctx = StepContext {
                        prior: None,
                        tree,
                        arena,
                        node: ch,
                        key: None,
                        child: None,
                        child_proof: None,
                        provisional: self.ctx.provisional,
                        shaping: &[],
                        inline_cache: None,
                    };
                    if let Some(Ok(FrameAnswer::Layout(id))) = cold.try_answer(
                        solver,
                        &QuestionKind::Layout(g.space),
                        &ctx,
                        Some(old),
                        budget,
                    ) {
                        out.hold.1 = Some(id);
                        if self.rec_obs {
                            out.run = cold.last_serial();
                        }
                    }
                }
                5 | 6 => {
                    let (width, height, p, b, pr) = if op == 5 {
                        let (w, h, p, b, pr) = solve_leaf_grid_item(
                            tree,
                            ch,
                            cs,
                            &mut g.space,
                            g.fit_inline,
                            cold.leaf_memos,
                            self.calc,
                        )?;
                        (w, h, p, b, pr)
                    } else {
                        let (w, h, p, pr) = solve_empty_grid_item(cs, &g.space, self.calc)?;
                        empty = (cs.display == Display::Block).then_some(LayoutUnit::ZERO);
                        (w, h, p, None, pr)
                    };
                    out.size = LayoutSize { width, height };
                    out.ov = LayoutRect {
                        width,
                        height,
                        ..Default::default()
                    };
                    out.bl = Baselines { first: b, last: b };
                    pad = p;
                    proof = pr;
                    a[13..].copy_from_slice(&[1, 1, (proof != HeightProof::Unproved) as i64]);
                    continue;
                }
                7 => {
                    if self.rec_obs {
                        out.run = cold.alloc_serial();
                    }
                    out.hold.1 = Some(arena.insert_leaf_in_space(
                        &g.space, info.deps, info.hints, info.epoch, ch, out.size, pad, cs.border,
                        out.bl, empty, proof,
                    ));
                }
                8 => return Some(out),
                _ => return None,
            }
            a[13] = out.hold.1.is_some() as i64;
            if let (true, Some(id)) = (kids, out.hold.1) {
                (out.size, out.ov, out.bl, a[14], a[15]) = arena.with(id, |f| {
                    (
                        f.size,
                        f.overflow_for_parent(cs),
                        f.baselines,
                        f.out_of_flow.is_empty() as i64,
                        (f.proof != HeightProof::Unproved) as i64,
                    )
                });
            }
        }
    }
    pub(super) fn measure_natural_height(
        &self,
        ch: NodeKey,
        info: &NodeInfo<'_>,
        kids: bool,
        leaf: bool,
        x: i64,
        w: LayoutUnit,
        old: FragmentId,
        cold: &mut ColdContext<'_>,
        budget: &mut Budget,
    ) -> Option<(LayoutUnit, Option<Prebuilt>)> {
        let mut g = ItemGeometry::new(
            (self.geom, self.s),
            (info.style, leaf),
            [(x, w), (0, LayoutUnit::ZERO)],
            true,
            self.calc,
        )
        .ok()?;
        let mut answer = self.dispatch(
            0,
            ch,
            info,
            kids,
            leaf,
            &mut g,
            old,
            Hold(self.ctx.arena, None),
            None,
            true,
            cold,
            budget,
        )?;
        let [m, n] = g.margin[1].map(|x| x.unwrap_or_default().raw());
        let height = k::gd_patch_measure(answer.size.height.raw(), m, n).unwrap();
        Some((
            LayoutUnit::from_raw(height),
            answer.hold.1.take().map(|id| (id, g.space, answer.run)),
        ))
    }
    pub(super) fn finalize_item(
        &self,
        idx: usize,
        ch: NodeKey,
        info: &NodeInfo<'_>,
        kids: bool,
        leaf: bool,
        area: [(i64, LayoutUnit); 2],
        old: FragmentId,
        prior: Option<Prebuilt>,
        cold: &mut ColdContext<'_>,
        budget: &mut Budget,
    ) -> Option<Final> {
        let hold = Hold(self.ctx.arena, prior.map(|p| p.0));
        let mut g = ItemGeometry::new(
            (self.geom, self.s),
            (info.style, leaf),
            area,
            false,
            self.calc,
        )
        .ok()?;
        let mut answer = self.dispatch(
            idx, ch, info, kids, leaf, &mut g, old, hold, prior, false, cold, budget,
        )?;
        let (off, _) = self.offset(info.style, &g, answer.size)?;
        Some((
            answer.hold.1.take()?,
            answer.size,
            answer.ov,
            answer.bl,
            off,
            answer.run,
            answer.reused,
        ))
    }
    pub(super) fn record_child_obs(
        &self,
        cold: &mut ColdContext<'_>,
        serial: Option<u64>,
        ch: NodeKey,
        display: Display,
        cell: ItemCell,
        row_auto: bool,
        id: FragmentId,
        run: u64,
        reused: bool,
    ) {
        let space = self.ctx.arena.with(id, |f| f.key.0);
        let sp = self.ctx.arena.space(space);
        let mut facts = [0; 32];
        for (slot, t) in facts
            .iter_mut()
            .zip(&self.cols[cell.col_start..cell.col_end])
        {
            *slot = (t.min == Breadth::Auto || t.max == Breadth::Auto) as u32;
        }
        let op = k::gd_patch_observe(
            serial.is_some() as u32,
            reused as u32,
            row_auto as u32,
            sp.fixed[0].is_some() as u32,
            sp.fixed[1].is_some() as u32,
            &facts[..cell.col_end - cell.col_start],
        )
        .unwrap();
        if op != 0 {
            cold.record_obs(ColdObs {
                parent: self.ctx.node,
                parent_solver: Solver::Grid,
                parent_run: serial.unwrap(),
                child: ch,
                child_solver: solver_for(display),
                child_run: (run != 0).then_some(run),
                fragment: id,
                space,
                ineligible: op == 2,
                measure_unconstrained_block: false,
                intrinsic_sizes: None,
            });
        }
    }
}

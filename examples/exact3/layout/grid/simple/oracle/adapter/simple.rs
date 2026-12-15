// Typed loans for one synchronous cold run. K chooses every operation.
// A taken fragment stays under Hold until the next transfer.
mod patch;
mod patch_env;
pub(crate) mod support;
use crate::geometry::*;
use crate::sizing::finalize_simple_tracks;
use crate::tracks::{Breadth, Track};
use alloc::vec::Vec;
use exact_layout::*;
use gd_native::simple::ffi as k;
use support::{
    exact_intrinsic_inline, item_min_inline_upper, parse_simple_placement, solve_empty_grid_item,
    solve_leaf_grid_item, ColPlace, PlacedGridItem, PrebuiltGuard, MAX_MIN_PROBE_DEPTH,
};
const MAX_SIMPLE_COLS: usize = 32;
const MAX_SIMPLE_ITEMS: usize = 4096;
fn u(x: i64) -> LayoutUnit {
    LayoutUnit::from_raw(x.try_into().unwrap())
}
fn raw(x: LayoutUnit) -> i64 {
    x.raw().into()
}
fn value(x: Option<LayoutUnit>) -> i64 {
    raw(x.unwrap_or_default())
}
fn opt(x: Option<LayoutUnit>) -> i64 {
    x.map_or(2147483648, raw)
}
fn some(x: i64) -> Option<LayoutUnit> {
    i32::try_from(x).ok().map(LayoutUnit::from_raw)
}
fn tag(b: Breadth) -> i64 {
    match b {
        Breadth::Auto => 1,
        Breadth::Fixed(_) => 0,
        Breadth::Flex(_) => 5,
        Breadth::MinContent => 2,
        Breadth::MaxContent => 3,
        Breadth::Fit(_) => 4,
    }
}
fn solver(d: Display) -> Solver {
    match k::gd_simple_solver(d as u32).unwrap() {
        1 => Solver::Block,
        2 => Solver::Flex,
        3 => Solver::Grid,
        _ => unreachable!(),
    }
}
fn visible(o: Overflow) -> bool {
    matches!(o, Overflow::Visible | Overflow::Clip)
}
struct Hold<'a>(&'a FragmentArena, Option<FragmentId>);
impl Drop for Hold<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.1.take() {
            self.0.release(id);
        }
    }
}

pub(crate) fn try_answer_cold_grid(
    kind: &QuestionKind,
    ctx: &StepContext<'_>,
    cold: &mut ColdContext<'_>,
    budget: &mut Budget,
) -> Option<Result<FrameAnswer, LayoutRefusal>> {
    let mark = cold.obs_mark();
    let result = drive(kind, ctx, cold, budget);
    if k::gd_try_answer_cold_grid(matches!(result, Some(Ok(_))) as u32).unwrap() == 0 {
        cold.truncate_obs(mark);
    }
    result
}

fn drive(
    kind: &QuestionKind,
    ctx: &StepContext<'_>,
    cold: &mut ColdContext<'_>,
    budget: &mut Budget,
) -> Option<Result<FrameAnswer, LayoutRefusal>> {
    let tree = ctx.tree;
    let node = ctx.node;
    let arena = ctx.arena;
    let provisional = ctx.provisional.is_some();
    let built = if provisional {
        false
    } else {
        cold.has_builtin(Solver::Grid)
    };
    if k::gd_simple_begin(
        provisional as u32,
        built as u32,
        cold.is_declined(node) as u32,
    )
    .unwrap()
        == 0
    {
        return None;
    }
    let (QuestionKind::Layout(sp) | QuestionKind::Measure(sp)) = kind else {
        return None;
    };
    let mut root = [0i64; 26];
    root[..5].copy_from_slice(&[
        sp.fragmentainer.is_some() as i64,
        sp.exclusions.is_some() as i64,
        (sp.writing != Writing::default()) as i64,
        (sp.available[0] == Available::MinContent) as i64,
        (sp.available[1] == Available::MinContent) as i64,
    ]);
    root[5] = 1;
    if k::gd_simple_root(&root).unwrap() == 0 {
        return None;
    }
    let info = tree.node_info(node);
    let style = info.style;
    let kids = info.children;
    let n = style.grid.columns.len();
    root[5..].copy_from_slice(&[
        style.display.is_grid_lanes() as i64,
        (style.display != Display::Grid) as i64,
        (style.writing != Writing::default()) as i64,
        style.aspect_ratio.is_some() as i64,
        (!non_scrolling_overflow(style)) as i64,
        style.columns.is_some() as i64,
        style.size[0].is_intrinsic_keyword() as i64,
        style.min_size[0].is_intrinsic_keyword() as i64,
        style.max_size[0].is_intrinsic_keyword() as i64,
        info.has_text as i64,
        info.has_leaf as i64,
        tree.text_style(node).properties.is_some() as i64,
        style.grid_container.auto_repeat[0].is_some() as i64,
        style.grid_container.auto_repeat[1].is_some() as i64,
        (style.grid_container.auto_flow.axis != GridFlowAxis::Row) as i64,
        n as i64,
        kids.len() as i64,
        cold.prev.is_some() as i64,
        (style.grid_container.auto_flow.packing == GridPacking::Sparse) as i64,
        budget.remaining as i64,
        0,
    ]);
    loop {
        match k::gd_simple_root(&root).unwrap() {
            1 => {
                return crate::lanes::incremental::try_answer_cold_grid_lanes(
                    kind, ctx, cold, budget,
                )
            }
            2 => {
                if let Some(ans) = patch::try_patch_prev_grid(kind, ctx, cold, budget) {
                    return Some(ans);
                }
                root[22] = 0;
                root[24] = budget.remaining.into();
            }
            3 => break,
            4 => {
                cold.mark_transient_decline();
                return None;
            }
            _ => return None,
        }
    }
    let calc = tree.calc_table();
    let geom = BoxGeometry::new(style, kind, calc).ok()?;
    let basis = geom.basis[0]?;
    let mut s = [0; 160];
    let initial = [
        kids.len() as i64,
        n as i64,
        style.grid.rows.len() as i64,
        value(resolve_length(style.gap[0], Some(basis), calc).ok()?),
        value(resolve_length(style.gap[1], geom.basis[1], calc).ok()?),
        raw(geom.start[0]),
        raw(geom.start[1]),
    ];
    let mut op = k::gd_simple_start(&initial, &mut s).unwrap();
    let mut cols = Vec::<Track>::with_capacity(n);
    let mut rows = Vec::<Track>::new();
    let mut items = Vec::<PlacedGridItem>::with_capacity(kids.len());
    let mut allow = [false; 3];
    let mut guard = None::<PrebuiltGuard<'_>>;
    let mut geo = None::<ItemGeometry>;
    let mut hold = Hold(arena, None);
    let mut placed = ChildList::default();
    let mut my_serial = 0;
    let mut size = LayoutSize::default();
    let mut overflow = LayoutRect::default();
    let mut scroll = None::<ScrollContent>;
    let mut prev_serial = None;
    let mut fsize = LayoutSize::default();
    let mut ov = LayoutRect::default();
    let mut reply = [0i64; 65];
    loop {
        let i = s[1] as usize;
        let a = &mut reply;
        match op {
            1 | 10 => {
                let (t, cycle) = if op == 1 {
                    Track::new(
                        i as i64,
                        (n, Some(&style.grid.columns[i])),
                        &[],
                        Some(basis),
                        calc,
                    )
                } else {
                    Track::new(
                        i as i64,
                        (style.grid.rows.len(), style.grid.rows.get(i)),
                        &style.grid_container.auto_tracks[1],
                        geom.basis[1],
                        calc,
                    )
                }
                .ok()?;
                a[..3].copy_from_slice(&[tag(t.min), tag(t.max), cycle as i64]);
                if op == 1 {
                    cols.push(t)
                } else {
                    rows.push(t)
                }
            }
            2 => {
                if i == 0 {
                    allow = [
                        cold.has_builtin(Solver::Block),
                        cold.has_builtin(Solver::Flex),
                        cold.has_builtin_leaf(),
                    ];
                }
                let node = kids[i];
                let ci = tree.node_info(node);
                let cs = ci.style;
                let mut child = [0; 25];
                child[0] = cs.display as i64;
                if cs.display != Display::None {
                    let mut x = visible(cs.overflow[0]);
                    let mut y = visible(cs.overflow[1]);
                    if !ci.children.is_empty() {
                        x = non_scrolling_overflow(cs);
                        y = x;
                    }
                    child[1..22].copy_from_slice(&[
                        (!matches!(cs.position, Position::Static | Position::Relative)) as i64,
                        cs.order as i64,
                        (cs.writing != Writing::default()) as i64,
                        cs.columns.is_some() as i64,
                        cs.size[0].is_intrinsic_keyword() as i64,
                        cs.min_size[0].is_intrinsic_keyword() as i64,
                        cs.max_size[0].is_intrinsic_keyword() as i64,
                        ci.has_text as i64,
                        ci.deps.nan_lengths as i64,
                        row_dependent_ratio(cs) as i64,
                        (!ci.children.is_empty()) as i64,
                        ci.has_leaf as i64,
                        allow[0] as i64,
                        allow[1] as i64,
                        allow[2] as i64,
                        cs.is_scroll_container() as i64,
                        x as i64,
                        y as i64,
                        cs.aspect_ratio.is_some() as i64,
                        cs.leaf_sizing.is_replaced() as i64,
                        matches!(cs.leaf_sizing, LeafSizing::Block { .. }) as i64,
                    ]);
                }
                let mut route = k::gd_simple_child(&child).unwrap();
                if route == 2 {
                    child[22] = tree.text_style(node).properties.is_some() as i64;
                    child[23] = 1;
                    child[24] = tree
                        .leaf_source(node)
                        .flatten()
                        .is_some_and(|x| x.natural_block_is_final())
                        as i64;
                    route = k::gd_simple_child(&child).unwrap();
                }
                a[0] = route.into();
                if route >= 3 {
                    for axis in 0..2 {
                        a[1 + axis] = matches!(
                            item_alignment(style, cs, axis).0,
                            AlignSelf::Baseline | AlignSelf::LastBaseline
                        ) as i64;
                    }
                    let (tag, lo, span) = match parse_simple_placement(
                        cs.grid_item.placement[0],
                        cs.grid_item.placement[1],
                        n,
                    )? {
                        ColPlace::Auto(span) => (0, 0, span),
                        ColPlace::Definite(lo, hi) => (1, lo, hi - lo),
                    };
                    a[3..6].copy_from_slice(&[tag, lo as i64, span as i64]);
                }
            }
            3 => {
                let cs = tree.style(kids[i]);
                let track = &cols[s[11] as usize];
                let e = box_edges(cs, None, calc).ok()?[0];
                let edges = resolve_signed_edges(&cs.margin, None, calc).ok()?;
                let border = |v| cs.specified_border_size(v, 0, e);
                a[..17].copy_from_slice(&[
                    cs.aspect_ratio.is_some() as i64,
                    cs.size[0].reads_basis(calc) as i64,
                    cs.min_size[0].reads_basis(calc) as i64,
                    cs.max_size[0].reads_basis(calc) as i64,
                    cs.padding.iter().any(|v| v.reads_basis(calc)) as i64,
                    cs.margin.contains(&LengthValue::Auto) as i64,
                    cs.margin.iter().any(|v| v.reads_basis(calc)) as i64,
                    0,
                    raw(e),
                    opt(resolve_length(cs.min_size[0], None, calc).ok()?.map(border)),
                    opt(resolve_length(cs.max_size[0], None, calc).ok()?.map(border)),
                    opt(resolve_length(cs.size[0], None, calc).ok()?.map(border)),
                    visible(cs.overflow[0]) as i64,
                    raw(edges[3]),
                    raw(edges[1]),
                    raw(track.base),
                    opt(track.limit),
                ]);
            }
            4 => {
                let (lo, hi) = exact_intrinsic_inline(
                    tree,
                    kids[i],
                    sp.env,
                    cold.leaf_memos,
                    MAX_MIN_PROBE_DEPTH,
                )?;
                a[0] = raw(lo);
                a[1] = raw(hi);
            }
            5 => {
                let t = &mut cols[s[11] as usize];
                t.base = u(s[17]);
                t.limit = some(s[18]);
            }
            6 => {
                let ch = kids[i];
                let cs = tree.style(ch);
                let has_kids = s[13] == 4;
                items.push(PlacedGridItem {
                    node: ch,
                    row: s[10] as usize,
                    col_start: s[11] as usize,
                    col_end: s[12] as usize,
                    has_kids,
                    is_leaf: s[13] == 3,
                    natural_reusable: has_kids && natural_grid_item(tree, ch, cs),
                    display: cs.display,
                    nat_size: [LayoutUnit::ZERO; 2],
                    nat_padding: LayoutSides::default(),
                    nat_border: cs.border,
                    nat_baseline: None,
                    nat_overflow: LayoutRect::default(),
                    nat_baselines: Baselines::default(),
                    nat_proof: HeightProof::Measured,
                    probe_avail_x: Available::MaxContent,
                    probe_fixed_x: None,
                    probe_percent_x: None,
                    probe_fit_inline: false,
                    obs_serial: 0,
                    obs_reused_prev: false,
                });
            }
            7 => {
                a[0] = raw(finalize_simple_tracks(
                    &mut cols,
                    u(s[19]),
                    Some(basis),
                    geom.limits[0][0],
                    geom.limits[0][1],
                    geom.align[0],
                ));
                for (j, c) in cols.iter().enumerate() {
                    a[1 + j] = raw(c.base);
                    a[33 + j] = c.start;
                }
                rows.reserve_exact(s[4] as usize);
            }
            8 => {
                a[0] = items[i].col_start as i64;
                a[1] = items[i].col_end as i64;
            }
            9 => {
                let node = items[i].node;
                a[0] = item_min_inline_upper(
                    tree,
                    node,
                    &tree.node_info(node),
                    sp.env,
                    cold.leaf_memos,
                )?;
            }
            11 | 22 => {
                if op == 11 && i == 0 {
                    guard = Some(PrebuiltGuard::new(arena, items.len()));
                }
                if op == 22 && i == 0 {
                    size = LayoutSize {
                        width: u(s[35]),
                        height: u(s[55]),
                    };
                    placed = ChildList::with_hint(items.len());
                    overflow = border_box(size);
                    scroll = style.is_scroll_container().then(ScrollContent::default);
                    if s[37] != 0 {
                        my_serial = if s[38] != 0 {
                            prev_serial?
                        } else {
                            cold.alloc_serial()
                        };
                    }
                }
                let it = &items[i];
                let r = &rows[it.row];
                a[..9].copy_from_slice(&[
                    it.col_start as i64,
                    it.col_end as i64,
                    it.row as i64,
                    r.start,
                    raw(r.base),
                    tag(r.min),
                    tag(r.max),
                    raw(r.base),
                    opt(r.limit),
                ]);
            }
            12 | 16 => {
                let it = &items[i];
                let cs = tree.style(it.node);
                let g = ItemGeometry::new(
                    (&geom, style),
                    (cs, it.is_leaf),
                    [(s[21], u(s[22])), (s[23], u(s[24]))],
                    op == 12,
                    calc,
                )
                .ok()?;
                a[..3].copy_from_slice(&[
                    it.has_kids as i64,
                    it.is_leaf as i64,
                    g.fit_inline as i64,
                ]);
                if op == 16 {
                    let fixed = g.space.fixed;
                    let present = guard.as_mut()?.ids[i].is_some();
                    a[3..19].copy_from_slice(&[
                        present as i64,
                        it.probe_fit_inline as i64,
                        (it.probe_percent_x == g.space.percent_basis[0]) as i64,
                        (it.probe_avail_x == g.space.available[0]) as i64,
                        (it.probe_fixed_x == fixed[0]) as i64,
                        fixed[1].is_some() as i64,
                        it.natural_reusable as i64,
                        fixed[1].is_some_and(|(_, d)| d.0) as i64,
                        value(fixed[1].map(|v| v.0)),
                        raw(it.nat_size[1]),
                        (cs.size[1] == LengthValue::Auto) as i64,
                        fixed[0].is_some() as i64,
                        (cs.leaf_sizing == LeafSizing::BlockText) as i64,
                        (cs.float == FloatSide::None) as i64,
                        g.space.ignore_own_size[0] as i64,
                        matches!(g.space.available[0], Available::Definite(_)) as i64,
                    ]);
                }
                geo = Some(g);
            }
            13 | 17 => {
                let g = geo.as_mut()?;
                let it = &mut items[i];
                let ci = tree.node_info(it.node);
                let cs = ci.style;
                let action = s[36];
                let mut oof = false;
                match action {
                    1 => {
                        hold.1 = Some(guard.as_mut()?.take(i)?);
                    }
                    2 => {
                        let id = lookup(ctx, cold, budget, i, it, &g.space, true)?;
                        hold.1 = Some(id);
                        (
                            it.nat_size,
                            it.nat_overflow,
                            it.nat_baselines,
                            it.nat_proof,
                            oof,
                        ) = arena.with(id, |f| {
                            (
                                [f.size.width, f.size.height],
                                f.overflow_for_parent(cs),
                                f.baselines,
                                f.proof,
                                !f.out_of_flow.is_empty(),
                            )
                        });
                        if op == 13 {
                            it.probe_avail_x = g.space.available[0];
                            it.probe_fixed_x = g.space.fixed[0];
                            it.probe_percent_x = g.space.percent_basis[0];
                            it.probe_fit_inline = g.fit_inline;
                            guard.as_mut()?.set(i, hold.1.take()?);
                        }
                    }
                    3 => {
                        let (w, h, p, b, proof) = solve_leaf_grid_item(
                            tree,
                            it.node,
                            cs,
                            &mut g.space,
                            g.fit_inline,
                            cold.leaf_memos,
                            calc,
                        )?;
                        it.nat_size = [w, h];
                        it.nat_padding = p;
                        it.nat_baseline = b;
                        it.nat_proof = proof;
                    }
                    4 => {
                        let (w, h, p, proof) = solve_empty_grid_item(cs, &g.space, calc)?;
                        it.nat_size = [w, h];
                        it.nat_padding = p;
                        it.nat_proof = proof;
                    }
                    6 => {}
                    7 => {
                        let Available::Definite(w) = g.space.available[0] else {
                            unreachable!()
                        };
                        let basis = g.space.percent_basis[0];
                        if resolve_length(cs.size[0], basis, calc).ok()?.is_none() {
                            g.space.fixed[0] = Some((
                                clamp_stretch(cs, 0, w, basis, basis, calc).ok()?,
                                Definite(true),
                            ));
                        }
                    }
                    _ => unreachable!(),
                }
                if op == 13 {
                    a[..4].copy_from_slice(&[
                        raw(it.nat_size[1]),
                        value(g.margin[1][0]),
                        value(g.margin[1][1]),
                        oof as i64,
                    ]);
                } else {
                    fsize = LayoutSize {
                        width: it.nat_size[0],
                        height: it.nat_size[1],
                    };
                    if action > 2 {
                        it.nat_baselines = Baselines {
                            first: it.nat_baseline,
                            last: it.nat_baseline,
                        };
                        it.nat_overflow = border_box(fsize);
                        hold.1 = Some(lookup(ctx, cold, budget, i, it, &g.space, false)?);
                    }
                    ov = it.nat_overflow;
                    a[..10].copy_from_slice(&[
                        g.offset(0, fsize.width),
                        g.offset(1, fsize.height),
                        raw(fsize.height),
                        opt(it.nat_baselines.first),
                        opt(it.nat_baselines.last),
                        it.nat_proof as i64,
                        oof as i64,
                        (cs.position == Position::Relative) as i64,
                        (cs.inset != [LengthValue::Auto; 4]) as i64,
                        it.obs_reused_prev as i64,
                    ]);
                }
            }
            14 => {
                let r = &mut rows[s[29] as usize];
                r.base = u(s[27]);
                r.limit = some(s[28]);
            }
            15 => {
                let y = finalize_simple_tracks(
                    &mut rows,
                    u(s[32]),
                    geom.basis[1],
                    geom.limits[1][0],
                    geom.limits[1][1],
                    geom.align[1],
                );
                a[..5].copy_from_slice(&[
                    raw(y),
                    raw(geom.edges[0]),
                    raw(geom.edges[1]),
                    cold.recording_obs() as i64,
                    cold.prev.is_some() as i64,
                ]);
                if cold.recording_obs() {
                    if let Some(pf) = cold.prev {
                        let norm = sp.normalize_for(info.deps, info.hints);
                        arena.with(pf, |f| {
                            a[5..10].copy_from_slice(&[
                                (f.node == node) as i64,
                                f.children.len() as i64,
                                f.out_of_flow.is_empty() as i64,
                                (f.provisional == ctx.provisional) as i64,
                                (arena.space(f.key.0) == norm) as i64,
                            ]);
                        });
                        prev_serial = cold.prev_serial(node);
                        a[10] = prev_serial.is_some() as i64;
                    }
                }
            }
            18 => {
                let cs = tree.style(items[i].node);
                let d = relative_offset(
                    cs.inset,
                    geo.as_ref()?.size.map(Some),
                    Writing::default(),
                    calc,
                )
                .ok()?;
                a[0] = raw(d.x);
                a[1] = raw(d.y);
            }
            19 => {
                let it = &items[i];
                let id = hold.1?;
                let offset = LayoutPoint {
                    x: u(s[45]),
                    y: u(s[46]),
                };
                if let Some(sc) = &mut scroll {
                    let m = geo.as_ref()?.margin;
                    let margin = LayoutSides {
                        top: m[1][0].unwrap_or_default(),
                        right: m[0][1].unwrap_or_default(),
                        bottom: m[1][1].unwrap_or_default(),
                        left: m[0][0].unwrap_or_default(),
                    };
                    sc.include_flow(offset, fsize, margin, geom.padding, [false; 2]);
                    sc.include_in_flow(ov, offset, style.scrollport(size), [false; 2]);
                } else {
                    overflow = union(overflow, ov, offset);
                }
                if s[47] != 0 {
                    let key = arena.with(id, |f| f.key.0);
                    let fixed = arena.space(key).fixed;
                    let ineligible = k::gd_simple_observe(
                        s[48],
                        s[25],
                        s[26],
                        fixed[0].is_some() as i64,
                        fixed[1].is_some() as i64,
                    )
                    .unwrap()
                        != 0;
                    cold.record_obs(ColdObs {
                        parent: node,
                        parent_solver: Solver::Grid,
                        parent_run: my_serial,
                        child: it.node,
                        child_solver: solver(it.display),
                        child_run: (it.obs_serial != 0).then_some(it.obs_serial),
                        fragment: id,
                        space: key,
                        ineligible,
                        measure_unconstrained_block: false,
                        intrinsic_sizes: None,
                    });
                }
                placed.push_retained(
                    arena,
                    PlacedChild {
                        offset,
                        fragment: hold.1.take()?,
                    },
                );
            }
            20 => {
                let tail = rows.last()?;
                a[..5].copy_from_slice(&[
                    rows[0].start,
                    tail.start,
                    raw(tail.base),
                    geom.definite_block as i64,
                    opt(geom.basis[1]),
                ]);
            }
            21 => {
                if let Some(sc) = &mut scroll {
                    sc.include_flow(
                        LayoutPoint {
                            x: u(s[49]),
                            y: u(s[50]),
                        },
                        LayoutSize {
                            width: u(s[51]),
                            height: u(s[52]),
                        },
                        LayoutSides::default(),
                        geom.padding,
                        [false; 2],
                    );
                }
                budget.charge(s[53] as u32);
                #[cfg(debug_assertions)]
                {
                    budget.layout_work.child_questions += s[5] as u32;
                }
                let scroll = scroll.and_then(|sc| sc.finish(style, size, [false; 2]));
                let overflow = scroll
                    .as_deref()
                    .map_or(overflow, |sc| sc.border_overflow(size));
                let proof = match s[54] {
                    0 => HeightProof::Definite,
                    1 => HeightProof::Measured,
                    2 => HeightProof::Unproved,
                    _ => unreachable!(),
                };
                let f = Fragment {
                    node,
                    key: ctx.key.unwrap_or_default(),
                    size,
                    children: placed,
                    baselines: Baselines {
                        first: Some(u(s[41])),
                        last: Some(u(s[43])),
                    },
                    padding: geom.padding,
                    border: style.border,
                    overflow,
                    scroll,
                    proof,
                    provisional: ctx.provisional,
                    ..Default::default()
                };
                let id = if ctx.key.is_some() {
                    arena.insert(f)
                } else {
                    arena.insert_in_space(sp, info.deps, info.hints, info.epoch, f)
                };
                if s[37] != 0 {
                    cold.set_last_serial(my_serial);
                }
                return Some(Ok(FrameAnswer::Layout(id)));
            }
            0 => return None,
            _ => unreachable!(),
        }
        op = k::gd_simple_step(op, a, &mut s).unwrap();
    }
}

fn lookup(
    ctx: &StepContext<'_>,
    cold: &mut ColdContext<'_>,
    budget: &mut Budget,
    i: usize,
    it: &mut PlacedGridItem,
    g: &ConstraintSpace,
    container: bool,
) -> Option<FragmentId> {
    let node = it.node;
    let tree = ctx.tree;
    let arena = ctx.arena;
    let ci = tree.node_info(node);
    let mut stage = 0;
    let mut hit = None;
    loop {
        let next = k::gd_simple_lookup(
            stage,
            cold.has_patched(node) as u32,
            cold.prev.is_some() as u32,
            container as u32,
            hit.is_some() as u32,
        )
        .unwrap();
        match next {
            1 => {
                hit = arena
                    .reuse_child_if_matches(cold.prev?, i, node, ci.epoch, g, ci.deps, ci.hints);
            }
            2 => {
                hit = cold.lookup_cached(
                    arena,
                    node,
                    solver(it.display),
                    g,
                    ci.deps,
                    ci.hints,
                    ci.epoch,
                );
            }
            3 => {
                let prior = cold
                    .prev
                    .and_then(|pf| arena.prev_child_at(pf, i, node))
                    .map(|(id, _)| id);
                let child = StepContext {
                    prior: None,
                    tree,
                    arena,
                    node,
                    key: None,
                    child: None,
                    child_proof: None,
                    provisional: ctx.provisional,
                    shaping: &[],
                    inline_cache: None,
                };
                let Ok(FrameAnswer::Layout(id)) = cold.try_answer(
                    solver(it.display),
                    &QuestionKind::Layout(*g),
                    &child,
                    prior,
                    budget,
                )?
                else {
                    return None;
                };
                hit = Some(id);
            }
            4 => {
                it.obs_reused_prev = false;
                it.obs_serial = if cold.recording_obs() {
                    cold.alloc_serial()
                } else {
                    0
                };
                let size = LayoutSize {
                    width: it.nat_size[0],
                    height: it.nat_size[1],
                };
                let empty =
                    (!it.is_leaf && it.display == Display::Block).then_some(LayoutUnit::ZERO);
                return Some(arena.insert_leaf_in_space(
                    g,
                    ci.deps,
                    ci.hints,
                    ci.epoch,
                    node,
                    size,
                    it.nat_padding,
                    it.nat_border,
                    it.nat_baselines,
                    empty,
                    it.nat_proof,
                ));
            }
            5 => {
                it.obs_reused_prev = stage == 1;
                it.obs_serial = if stage == 3 && cold.recording_obs() {
                    cold.last_serial()
                } else {
                    0
                };
                return hit;
            }
            _ => return None,
        }
        stage = next;
    }
}

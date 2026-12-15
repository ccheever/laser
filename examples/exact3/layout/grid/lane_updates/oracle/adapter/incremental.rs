// Only typed API values live here. The update continuation and draft
// decisions are written by gd_update_step for the lifetime of one trial.
use super::{
    child_solver, grid_axis_for, lane_line, lanes_item_geometry, resolve_tolerance, span_extent,
    try_resolve_definite_tracks,
};
use crate::geometry::*;
use crate::repeat::RepeatPlan;
use crate::simple_inline::support::{solve_empty_grid_item, solve_leaf_grid_item};
use alloc::{rc::Rc, vec::Vec};
use exact_layout::*;
use gd_native::updates::ffi as k;

fn raw(x: LayoutUnit) -> i64 {
    x.raw().into()
}
fn unit(x: i64) -> LayoutUnit {
    LayoutUnit::from_raw(x as i32)
}
fn val(x: Option<LayoutUnit>) -> i64 {
    raw(x.unwrap_or_default())
}
fn rect(r: LayoutRect) -> [i64; 4] {
    [raw(r.x), raw(r.y), raw(r.width), raw(r.height)]
}
fn unpack(v: &[i64]) -> LayoutRect {
    LayoutRect {
        x: unit(v[0]),
        y: unit(v[1]),
        width: unit(v[2]),
        height: unit(v[3]),
    }
}
fn lines(style: &BoxStyle, axis: usize) -> [i64; 4] {
    let [(a, x), (b, y)] = style.grid_item.placement[axis].map(lane_line);
    [a.into(), x, b.into(), y]
}
fn idx(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}
fn len(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

struct Inputs<'a> {
    info: &'a NodeInfo<'a>,
    space: &'a ConstraintSpace,
    geom: BoxGeometry,
    axis: usize,
    starts: Vec<i64>,
    sizes: Vec<LayoutUnit>,
    equal: bool,
    inner: LayoutUnit,
    gap: LayoutUnit,
    stack_gap: LayoutUnit,
    tolerance: i64,
    infinite: bool,
    allowed: [i64; 3],
}

pub(crate) fn try_answer_cold_grid_lanes(
    kind: &QuestionKind,
    ctx: &StepContext<'_>,
    cold: &mut ColdContext<'_>,
    budget: &mut Budget,
) -> Option<Result<FrameAnswer, LayoutRefusal>> {
    let (QuestionKind::Layout(sp) | QuestionKind::Measure(sp)) = kind else {
        return None;
    };
    let tree = ctx.tree;
    let node = ctx.node;
    let info = tree.node_info(node);
    let style = info.style;
    let gate = [
        ctx.provisional.is_some() as i64,
        cold.has_builtin(Solver::Grid) as i64,
        cold.is_declined(node) as i64,
        sp.fragmentainer.is_some() as i64,
        sp.exclusions.is_some() as i64,
        (sp.writing == Writing::default()) as i64,
        (sp.available[0] == Available::MinContent) as i64,
        (sp.available[1] == Available::MinContent) as i64,
        style.display as i64,
        (style.writing == Writing::default()) as i64,
        style.aspect_ratio.is_some() as i64,
        non_scrolling_overflow(style) as i64,
        style.columns.is_some() as i64,
        info.has_text as i64,
        info.has_leaf as i64,
        tree.text_style(node).properties.is_some() as i64,
        idx(info.children.len()),
    ];
    if k::gd_update_parent(&gate).unwrap() == 0 {
        return None;
    }
    let calc = tree.calc_table();
    let geom = BoxGeometry::new(style, kind, calc).ok()?;
    let axis = grid_axis_for(style);
    let stack = 1 - axis;
    let mut repeat = RepeatPlan::default();
    let mut pending = style.grid_container.auto_repeat[axis].is_some();
    let mut steps = 0;
    loop {
        match k::gd_update_repeat(pending as u32, steps).unwrap() {
            1 => {
                pending = !repeat.step(style, axis, &geom, calc).ok()?;
                steps += 1;
            }
            2 => break,
            _ => return None,
        }
    }
    let (tracks, gap, inner) = try_resolve_definite_tracks(style, &geom, axis, &repeat, calc)?;
    let width: Vec<_> = tracks.iter().map(|t| raw(t.base)).collect();
    let gap_reply = resolve_length(style.gap[stack], geom.basis[stack], calc).ok()?;
    let mut track_reply = [0; 2];
    if k::gd_update_tracks(val(gap_reply) as i32, &width, &mut track_reply).unwrap() == 0 {
        return None;
    }
    let (tolerance, infinite) =
        resolve_tolerance(style, tree.text_style(node), geom.basis[stack], calc).ok()?;
    let p = Inputs {
        info: &info,
        space: sp,
        geom,
        axis,
        starts: tracks.iter().map(|t| t.start).collect(),
        sizes: tracks.iter().map(|t| t.base).collect(),
        equal: track_reply[1] != 0,
        inner,
        gap,
        stack_gap: unit(track_reply[0]),
        tolerance,
        infinite,
        allowed: [
            cold.has_builtin(Solver::Block) as i64,
            cold.has_builtin(Solver::Flex) as i64,
            cold.has_builtin_leaf() as i64,
        ],
    };
    let prior = cold
        .prev
        .and_then(|pf| ctx.arena.lanes_record(node).map(|r| (pf, r)));
    let (matched, prev_len) = if let Some((pf, r)) = &prior {
        let mut matches = [
            (r.fragment == *pf) as i64,
            (r.grid_axis as usize == axis) as i64,
            (r.grid_gap == gap) as i64,
            (r.stack_gap == p.stack_gap) as i64,
            (r.tolerance == tolerance) as i64,
            (r.tolerance_infinite == infinite) as i64,
            (r.content_start.x == p.geom.start[0]) as i64,
            (r.content_start.y == p.geom.start[1]) as i64,
            (r.padding == p.geom.padding) as i64,
            (r.border == style.border) as i64,
            (r.justify_items == style.grid_container.justify_items) as i64,
            (r.align_items == style.align_items) as i64,
            (r.track_starts == p.starts) as i64,
            (r.track_sizes == p.sizes) as i64,
            0,
        ];
        // A stale record may refer to a space that has already been released.
        if k::gd_update_record(&matches[..14]).unwrap() == 2 {
            matches[14] =
                (ctx.arena.space(r.space) == sp.normalize_for(info.deps, info.hints)) as i64;
        }
        (k::gd_update_record(&matches).unwrap(), len(r.items.len()))
    } else {
        (0, 0)
    };
    let mut mode =
        k::gd_update_route(axis as u32, matched, len(info.children.len()), prev_len).unwrap();
    loop {
        let mark = cold.obs_mark();
        let previous = if mode == 1 {
            None
        } else {
            prior.as_ref().map(|(id, r)| (*id, r.as_ref()))
        };
        let answer = trial(&p, mode, previous, ctx, cold, budget);
        let action = k::gd_try_answer_cold_grid_lanes(mode, answer.is_some() as u32).unwrap();
        if action == 2 {
            return Some(Ok(FrameAnswer::Layout(answer.unwrap())));
        }
        cold.truncate_obs(mark);
        if action == 0 {
            return None;
        }
        mode = action;
    }
}

struct Held<'a> {
    arena: &'a FragmentArena,
    id: Option<FragmentId>,
    run: u64,
    solver: Solver,
    answer: [i64; 15],
}
impl Drop for Held<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.id.take() {
            self.arena.release(id);
        }
    }
}

fn solve<'a>(
    p: &Inputs<'_>,
    ch: NodeKey,
    s: &[i64],
    previous: Option<FragmentId>,
    ctx: &'a StepContext<'_>,
    cold: &mut ColdContext<'_>,
    budget: &mut Budget,
) -> Option<Held<'a>> {
    let tree = ctx.tree;
    let calc = tree.calc_table();
    let info = tree.node_info(ch);
    let cs = info.style;
    let tag = k::gd_update_child(&[
        cs.display as i64,
        cs.position as i64,
        cs.order as i64,
        (cs.writing == Writing::default()) as i64,
        cs.columns.is_some() as i64,
        info.has_text as i64,
        info.deps.nan_lengths as i64,
        (!info.children.is_empty()) as i64,
        info.has_leaf as i64,
        p.allowed[0],
        p.allowed[1],
        p.allowed[2],
        non_scrolling_overflow(cs) as i64,
        cs.aspect_ratio.is_some() as i64,
        cs.is_scroll_container() as i64,
        cs.overflow[0] as i64,
        cs.overflow[1] as i64,
        cs.leaf_sizing.is_replaced() as i64,
        matches!(cs.leaf_sizing, LeafSizing::Block { .. }) as i64,
        tree.text_style(ch).properties.is_some() as i64,
        (info.has_leaf
            && tree
                .leaf_source(ch)
                .flatten()
                .is_some_and(|src| src.natural_block_is_final())) as i64,
    ])
    .unwrap();
    if tag == 0 {
        return None;
    }
    let solver = child_solver(cs.display);
    let start = s[32] as usize;
    let width = span_extent(&p.starts, &p.sizes, start, s[33] as usize);
    let mut geom = lanes_item_geometry(
        &p.geom,
        p.info.style,
        cs,
        info.has_leaf,
        p.axis,
        p.starts[start],
        width,
        s[34],
        calc,
    )
    .ok()?;
    let (id, run, sz, ov, bl, proof) = if tag == 1 {
        let (id, run) = if let Some(id) = cold.lookup_cached(
            ctx.arena,
            ch,
            solver,
            &geom.space,
            info.deps,
            info.hints,
            info.epoch,
        ) {
            (id, 0)
        } else {
            let question = QuestionKind::Layout(geom.space.clone());
            let child = StepContext {
                prior: None,
                tree,
                arena: ctx.arena,
                node: ch,
                key: None,
                child: None,
                child_proof: None,
                provisional: ctx.provisional,
                shaping: &[],
                inline_cache: None,
            };
            let Some(Ok(FrameAnswer::Layout(id))) =
                cold.try_answer(solver, &question, &child, previous, budget)
            else {
                return None;
            };
            (id, cold.last_serial())
        };
        let (sz, ov, bl, proof, empty) = ctx.arena.with(id, |f| {
            (
                f.size,
                f.overflow_for_parent(cs),
                f.baselines,
                f.proof,
                f.out_of_flow.is_empty(),
            )
        });
        if k::gd_update_accept(empty as u32).unwrap() == 0 {
            ctx.arena.release(id);
            return None;
        }
        (id, run, sz, ov, bl, proof)
    } else {
        let (w, h, pad, bl, empty, proof) = if tag == 2 {
            let (w, h, pad, b, proof) = solve_leaf_grid_item(
                tree,
                ch,
                cs,
                &mut geom.space,
                geom.fit_inline,
                cold.leaf_memos,
                calc,
            )?;
            (w, h, pad, Baselines { first: b, last: b }, None, proof)
        } else {
            let (w, h, pad, proof) = solve_empty_grid_item(cs, &geom.space, calc)?;
            (
                w,
                h,
                pad,
                Baselines::default(),
                (cs.display == Display::Block).then_some(LayoutUnit::ZERO),
                proof,
            )
        };
        let size = LayoutSize {
            width: w,
            height: h,
        };
        let run = cold.alloc_serial();
        let id = ctx.arena.insert_leaf_in_space(
            &geom.space,
            info.deps,
            info.hints,
            info.epoch,
            ch,
            size,
            pad,
            cs.padding_edge_inset(),
            bl,
            empty,
            proof,
        );
        (
            id,
            run,
            size,
            LayoutRect {
                width: w,
                height: h,
                ..Default::default()
            },
            bl,
            proof,
        )
    };
    let mut held = Held {
        arena: ctx.arena,
        id: Some(id),
        run,
        solver,
        answer: [0; 15],
    };
    let stack = 1 - p.axis;
    let relative = k::gd_update_relative(
        cs.position as u32,
        (cs.inset == [LengthValue::Auto; 4]) as u32,
    )
    .unwrap();
    let delta = if relative != 0 {
        relative_offset(
            cs.inset,
            [Some(geom.size[0]), (p.axis == 1).then_some(geom.size[1])],
            Writing::default(),
            calc,
        )
        .ok()?
    } else {
        LayoutPoint::default()
    };
    let offset = geom.offset(p.axis, [sz.width, sz.height][p.axis]);
    let a = [
        p.axis as i64,
        raw(p.geom.start[stack]),
        s[34],
        val(geom.margin[stack][0]),
        val(geom.margin[stack][1]),
        offset,
        raw(sz.width),
        raw(sz.height),
        relative.into(),
        raw(delta.x),
        raw(delta.y),
        p.geom.basis[1].is_some() as i64,
        raw(ov.x),
        raw(ov.y),
        raw(ov.width),
        raw(ov.height),
        raw(p.inner),
        raw(p.geom.edges[0]),
    ];
    assert_eq!(k::gd_update_offset(&a, &mut held.answer[..5]).unwrap(), 1);
    held.answer[5..11].copy_from_slice(&[
        proof as i64,
        raw(sz.height),
        bl.first.is_some() as i64,
        val(bl.first),
        bl.last.is_some() as i64,
        val(bl.last),
    ]);
    held.answer[11..].copy_from_slice(&rect(ov));
    Some(held)
}

fn trial(
    p: &Inputs<'_>,
    mode: u32,
    prior: Option<(FragmentId, &LanesRecord)>,
    ctx: &StepContext<'_>,
    cold: &mut ColdContext<'_>,
    budget: &mut Budget,
) -> Option<FragmentId> {
    let node = ctx.node;
    let arena = ctx.arena;
    let kids = p.info.children;
    let n = kids.len();
    let count = p.sizes.len();
    let mut s = [0i64; 240];
    let mut a = [0i64; 156];
    let mut serial = None;
    a[..9].copy_from_slice(&[
        mode.into(),
        idx(n),
        idx(p.axis),
        idx(count),
        raw(p.stack_gap),
        p.tolerance,
        p.infinite as i64,
        p.geom.basis[1].is_some() as i64,
        cold.recording_obs() as i64,
    ]);
    if let Some((pf, r)) = prior {
        serial = if cold.recording_obs() {
            cold.prev_serial(node)
        } else {
            None
        };
        let dirty = cold.bookmark_dirty(node, pf);
        let (first, end) = dirty.unwrap_or_default();
        let (length, proof, b, ov) =
            arena.with(pf, |f| (f.children.len(), f.proof, f.baselines, f.overflow));
        a[9..17].copy_from_slice(&[
            serial.is_some() as i64,
            idx(r.items.len()),
            idx(length),
            r.overflow_contained as i64,
            idx(r.checkpoints.len()),
            dirty.is_some() as i64,
            idx(first),
            idx(end),
        ]);
        a[18..23].copy_from_slice(&[
            (proof != HeightProof::Unproved) as i64,
            b.first.is_some() as i64,
            val(b.first),
            b.last.is_some() as i64,
            val(b.last),
        ]);
        a[23..27].copy_from_slice(&rect(ov));
    }
    a[17] = budget.remaining.into();
    a[27] = p.equal as i64;
    for (pair, (&x, &w)) in a[28..]
        .chunks_exact_mut(2)
        .zip(p.starts.iter().zip(&p.sizes))
    {
        pair.copy_from_slice(&[x, raw(w)]);
    }
    let mut request = k::gd_update_step(0, &a[..28 + 2 * count], &mut s).unwrap();
    let mut list = ChildList::default();
    let mut items = LaneItemList::default();
    let mut checkpoints = Vec::new();
    let mut held = None;
    let mut old = None;
    loop {
        let i = s[4] as usize;
        let slot = s[31] as usize;
        let reply = match request {
            0 | 15 => return None,
            1 => {
                cold.mark_transient_decline();
                return None;
            }
            2 => {
                if let Some((pf, r)) = prior {
                    // Prefix retention mutates the arena. End the read loan first.
                    let children = arena.with(pf, |f| f.children.clone());
                    list = if mode == 2 {
                        children.clone_prefix(arena, r.items.len())
                    } else {
                        children
                    };
                    items = r.items.clone();
                    checkpoints = r.checkpoints.clone();
                } else {
                    serial = Some(cold.alloc_serial());
                    list = ChildList::with_hint(n);
                    if p.axis == 0 {
                        items = LaneItemList::with_capacity(n);
                        checkpoints = Vec::with_capacity(n.div_ceil(LANE_CHECKPOINT_STRIDE));
                    }
                }
                0
            }
            3 => {
                let ch = kids[i];
                let id = arena.with(prior?.0, |f| f.children.get(i).map(|pc| pc.fragment))?;
                let (same, epoch) =
                    arena.with(id, |f| (f.node == ch, f.key.1 == ctx.tree.epoch(ch)));
                a[..3].copy_from_slice(&[cold.has_patched(ch) as i64, same as i64, epoch as i64]);
                3
            }
            4 => {
                if let Some(overlays) = cold.bookmark_overlays(node, prior?.0) {
                    for &index in overlays {
                        let check = |facts: &[i64]| {
                            k::gd_update_overlay(
                                len(index),
                                s[45] as u32,
                                s[5] as u32,
                                s[6] as u32,
                                facts,
                            )
                            .unwrap()
                        };
                        if check(&[]) == 1 {
                            continue;
                        }
                        let pc = *list.get(index)?;
                        let id = cold.patched_fragment(kids[index])?;
                        let facts = [
                            1,
                            (id == pc.fragment) as i64,
                            (arena.with(id, |f| f.size) == arena.with(pc.fragment, |f| f.size))
                                as i64,
                        ];
                        match check(&facts) {
                            1 => (),
                            3 => list.replace(arena, index, PlacedChild { fragment: id, ..pc }),
                            _ => return None,
                        }
                    }
                }
                0
            }
            5 | 6 | 8 | 16 => {
                let r = prior?.1;
                let (j, cursor, mask, depth) = if request == 6 || request == 8 {
                    let cp = r.checkpoints.get(slot)?;
                    (cp.item_idx, cp.cursor, cp.has_item, &cp.running_pos)
                } else {
                    (
                        r.items.len(),
                        r.tail_cursor,
                        r.tail_has_item,
                        &r.tail_running_pos,
                    )
                };
                a[..3].copy_from_slice(&[idx(j), cursor.into(), mask as i64]);
                a.get_mut(3..3 + depth.len())?.copy_from_slice(depth);
                3 + depth.len()
            }
            7 => {
                let item = items.get(i)?;
                let pair = lines(ctx.tree.style(kids[i]), 0);
                a[..6].copy_from_slice(&[
                    item.start_lane.into(),
                    item.span.into(),
                    item.stack_start.into(),
                    item.outer_stack.into(),
                    pair[0],
                    pair[2],
                ]);
                6
            }
            9 => {
                let cp = Rc::new(LaneCheckpoint {
                    item_idx: i,
                    cursor: s[8] as u32,
                    has_item: s[9] as u64,
                    running_pos: s[48..48 + count].to_vec(),
                });
                if let Some(dst) = checkpoints.get_mut(slot) {
                    *dst = cp
                } else {
                    checkpoints.push(cp)
                }
                0
            }
            10 => {
                let ch = kids[i];
                a[..4].copy_from_slice(&lines(ctx.tree.style(ch), p.axis));
                a[4..13].fill(0);
                if mode == 3 {
                    let pc = *list.get(i)?;
                    old = Some(pc);
                    let item = items.get(i)?;
                    let (same, epoch) = arena.with(pc.fragment, |f| {
                        (f.node == ch, f.key.1 == ctx.tree.epoch(ch))
                    });
                    a[4..13].copy_from_slice(&[
                        item.start_lane.into(),
                        item.span.into(),
                        item.stack_start.into(),
                        item.outer_stack.into(),
                        raw(pc.offset.x),
                        raw(pc.offset.y),
                        cold.has_patched(ch) as i64,
                        same as i64,
                        epoch as i64,
                    ]);
                }
                a[13] = budget.remaining.into();
                14
            }
            11 => {
                let ch = kids[i];
                let prev = match mode {
                    1 => cold
                        .prev
                        .and_then(|pf| arena.prev_child_at(pf, i, ch))
                        .map(|(id, _)| id),
                    3 => Some(old?.fragment),
                    _ => None,
                };
                let child = solve(p, ch, &s, prev, ctx, cold, budget)?;
                a[..15].copy_from_slice(&child.answer);
                held = Some(child);
                15
            }
            12 => {
                let mask = s[39];
                let offset = LayoutPoint {
                    x: unit(s[37]),
                    y: unit(s[38]),
                };
                if mask & 4 != 0 {
                    let child = held.as_ref()?;
                    let id = child.id?;
                    cold.record_obs(ColdObs {
                        parent: node,
                        parent_solver: Solver::Grid,
                        parent_run: serial.unwrap_or_default(),
                        child: kids[i],
                        child_solver: child.solver,
                        child_run: (child.run != 0).then_some(child.run),
                        fragment: id,
                        space: arena.with(id, |f| f.key.0),
                        ineligible: false,
                        measure_unconstrained_block: false,
                        intrinsic_sizes: None,
                    });
                }
                if mask & 16 != 0 {
                    let fragment = held.as_mut()?.id.take()?;
                    list.push_retained(arena, PlacedChild { offset, fragment });
                }
                if mask & 1 != 0 {
                    let fragment = held
                        .as_ref()
                        .and_then(|h| h.id)
                        .or_else(|| old.map(|pc| pc.fragment))?;
                    list.replace(arena, i, PlacedChild { offset, fragment });
                }
                if mask & 8 != 0 {
                    drop(held.take());
                }
                if mask & 2 != 0 {
                    let item = LaneItemRecord {
                        start_lane: s[32] as u16,
                        span: s[33] as u16,
                        stack_start: s[34] as i32,
                        outer_stack: s[36] as i32,
                    };
                    if mode == 3 {
                        items.set(i, item)
                    } else {
                        items.push(item)
                    }
                }
                0
            }
            13 => {
                let pc = list.get(n - 1)?;
                let (height, b) = arena.with(pc.fragment, |f| (f.size.height, f.baselines));
                a[..6].copy_from_slice(&[
                    raw(pc.offset.y),
                    raw(height),
                    b.first.is_some() as i64,
                    val(b.first),
                    b.last.is_some() as i64,
                    val(b.last),
                ]);
                6
            }
            14 => break,
            _ => unreachable!(),
        };
        request = k::gd_update_step(request, &a[..reply], &mut s).unwrap();
    }
    budget.charge(s[29] as u32);
    #[cfg(debug_assertions)]
    {
        budget.layout_work.child_questions += s[40] as u32;
    }
    let stack = 1 - p.axis;
    let basis = p.geom.basis[stack];
    let [low, high] = p.geom.limits[stack];
    a[..17].copy_from_slice(&[
        idx(p.axis),
        raw(p.inner),
        basis.is_some() as i64,
        val(basis),
        raw(low),
        raw(high),
        raw(p.geom.edges[0]),
        raw(p.geom.edges[1]),
        s[14],
        s[20],
        s[21],
        s[22],
        s[23],
        p.geom.definite_block as i64,
        s[15],
        1,
        s[41],
    ]);
    a[17..17 + count].copy_from_slice(&s[48..48 + count]);
    let mut result = [0; 9];
    assert_eq!(
        k::gd_update_finish(&a[..17 + count], &mut result).unwrap(),
        1
    );
    let frag = Fragment {
        node,
        key: ctx.key.unwrap_or_default(),
        size: LayoutSize {
            width: unit(result[0]),
            height: unit(result[1]),
        },
        children: list,
        baselines: Baselines {
            first: (s[16] != 0).then(|| unit(s[17])),
            last: (s[18] != 0).then(|| unit(s[19])),
        },
        padding: p.geom.padding,
        border: p.info.style.border,
        overflow: unpack(&result[2..]),
        proof: [
            HeightProof::Definite,
            HeightProof::Measured,
            HeightProof::Unproved,
        ][result[6] as usize],
        provisional: ctx.provisional,
        ..Default::default()
    };
    let id = if ctx.key.is_some() {
        arena.insert(frag)
    } else {
        arena.insert_in_space(p.space, p.info.deps, p.info.hints, p.info.epoch, frag)
    };
    let serial = serial.unwrap_or_default();
    if result[7] != 0 {
        let record = LanesRecord {
            fragment: id,
            space: arena.with(id, |f| f.key.0),
            run_serial: serial,
            grid_axis: p.axis as u8,
            track_starts: p.starts.clone(),
            track_sizes: p.sizes.clone(),
            equal_tracks: p.equal,
            grid_gap: p.gap,
            stack_gap: p.stack_gap,
            tolerance: p.tolerance,
            tolerance_infinite: p.infinite,
            content_start: LayoutPoint {
                x: p.geom.start[0],
                y: p.geom.start[1],
            },
            padding: p.geom.padding,
            border: p.info.style.border,
            justify_items: p.info.style.grid_container.justify_items,
            align_items: p.info.style.align_items,
            checkpoints,
            overflow_contained: s[14] != 0,
            tail_cursor: s[8] as u32,
            tail_running_pos: s[48..48 + count].to_vec(),
            tail_has_item: s[9] as u64,
            items,
        };
        arena.set_lanes_record(node, Some(Rc::new(record)));
    }
    if s[41] != 0 {
        cold.set_last_serial(serial)
    }
    if result[8] != 0 {
        cold.record_bookmark(node, id, serial)
    }
    Some(id)
}

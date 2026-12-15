// K owns the continuation. This module fills the opaque API loans and
// applies requests to a private ChildList until publication or rollback.
use super::patch_env::{rect_fits_in_box, ItemCell, PatchEnv};
use crate::geometry::*;
use crate::simple_inline::support::{
    exact_intrinsic_inline, item_min_inline_upper, MAX_MIN_PROBE_DEPTH,
};
use crate::sizing::finalize_simple_tracks;
use crate::style::ContentAlign;
use crate::tracks::{Breadth, Track};
use alloc::{vec, vec::Vec};
use exact_layout::*;
use gd_native::patch::ffi as k;
fn unit(x: i64) -> LayoutUnit {
    LayoutUnit::from_raw(x as i32)
}
fn raw(x: LayoutUnit) -> i64 {
    x.raw().into()
}
fn val(x: Option<LayoutUnit>) -> i64 {
    raw(x.unwrap_or_default())
}
fn optional(x: Option<LayoutUnit>) -> i64 {
    x.map(raw).unwrap_or(2147483648)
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
fn start(align: ContentAlign) -> i64 {
    matches!(align, ContentAlign::Start | ContentAlign::Stretch) as i64
}
fn cell_at(cells: &[i64], i: usize) -> ItemCell {
    let r = &cells[34 + 4 * i..];
    ItemCell {
        row_start: r[0] as usize,
        row_end: r[1] as usize,
        col_start: r[2] as usize,
        col_end: r[3] as usize,
    }
}
type Saved = (FragmentId, ConstraintSpace, u64);
struct SavedChildren<'a>(&'a FragmentArena, [Option<Saved>; 32]);
impl Drop for SavedChildren<'_> {
    fn drop(&mut self) {
        for (id, _, _) in self.1.iter_mut().filter_map(Option::take) {
            self.0.release(id);
        }
    }
}
pub(super) fn try_patch_prev_grid(
    kind: &QuestionKind,
    ctx: &StepContext<'_>,
    cold: &mut ColdContext<'_>,
    budget: &mut Budget,
) -> Option<Result<FrameAnswer, LayoutRefusal>> {
    let mark = cold.obs_mark();
    let res = drive(kind, ctx, cold, budget);
    if k::gd_try_patch_prev_grid(res.is_some() as u32).unwrap() == 0 {
        cold.truncate_obs(mark);
    }
    res.map(|id| Ok(FrameAnswer::Layout(id)))
}
fn drive(
    kind: &QuestionKind,
    ctx: &StepContext<'_>,
    cold: &mut ColdContext<'_>,
    budget: &mut Budget,
) -> Option<FragmentId> {
    let (QuestionKind::Layout(sp) | QuestionKind::Measure(sp)) = kind else {
        return None;
    };
    let pf = cold.prev?;
    let arena = ctx.arena;
    let tree = ctx.tree;
    let node = ctx.node;
    let info = tree.node_info(node);
    let kids = info.children;
    let style = info.style;
    let n = style.grid.columns.len();
    if k::gd_patch_admit(kids.len() as u64, n as u64).unwrap() == 0 {
        return None;
    }
    let calc = tree.calc_table();
    let g = BoxGeometry::new(style, kind, calc).ok()?;
    let basis = g.basis[0]?;
    let mut cols = Vec::with_capacity(n);
    let mut a = Vec::with_capacity(48 + 3 * n + 3 * kids.len());
    a.resize(48, 0i64);
    let dense = style.grid_container.auto_flow.packing == GridPacking::Dense;
    a[..3].copy_from_slice(&[kids.len() as i64, n as i64, dense as i64]);
    for (i, t) in style.grid.columns.iter().enumerate() {
        let (tr, cyclic) = Track::new(i as i64, (n, Some(t)), &[], Some(basis), calc).ok()?;
        a.extend([tag(tr.min), tag(tr.max), cyclic as i64]);
        cols.push(tr);
    }
    let (key, old, bl, proof, mut list) = arena.with(pf, |f| {
        a[3..13].copy_from_slice(&[
            (f.node == node) as i64,
            (info.style_epoch <= f.key.1) as i64,
            (f.children.len() == kids.len()) as i64,
            f.out_of_flow.is_empty() as i64,
            (f.padding == g.padding) as i64,
            (f.border == style.border) as i64,
            (f.provisional == ctx.provisional) as i64,
            f.scroll.is_none() as i64,
            (f.proof != HeightProof::Unproved) as i64,
            (f.overflow == border_box(f.size)) as i64,
        ]);
        (f.key.0, f.size, f.baselines, f.proof, f.children.clone())
    });
    if k::gd_patch_previous(&a).unwrap() == 0 {
        return None;
    }
    let prev = arena.space(key);
    let norm = sp.normalize_for(info.deps, info.hints);
    let mut relaxed = prev;
    relaxed.fixed[1] = norm.fixed[1];
    relaxed.available[1] = norm.available[1];
    relaxed.percent_basis[1] = norm.percent_basis[1];
    let serial = if cold.recording_obs() {
        cold.prev_serial(node)
    } else {
        None
    };
    a[13..45].copy_from_slice(&[
        (prev == norm) as i64,
        (style.size[1] == LengthValue::Auto) as i64,
        (style.min_size[1] == LengthValue::Auto) as i64,
        (style.max_size[1] == LengthValue::Auto) as i64,
        (!style.gap[1].reads_basis(calc)) as i64,
        style.grid.rows.is_empty() as i64,
        style.grid_container.auto_tracks[1].is_empty() as i64,
        start(g.align[1]),
        (prev.fixed[1] == Some((old.height, Definite(true)))) as i64,
        (relaxed == norm) as i64,
        norm.fixed[1].is_some() as i64,
        norm.fixed[1].is_some_and(|(_, d)| d.0) as i64,
        val(norm.fixed[1].map(|p| p.0)),
        cold.recording_obs() as i64,
        serial.is_some() as i64,
        budget.remaining.into(),
        val(resolve_length(style.gap[0], Some(basis), calc).ok()?),
        val(resolve_length(style.gap[1], g.basis[1], calc).ok()?),
        raw(g.start[1]),
        raw(g.edges[1]),
        g.basis[1].is_some() as i64,
        raw(g.limits[1][0]),
        raw(g.limits[1][1]),
        raw(old.width),
        raw(old.height),
        proof as i64,
        bl.first.is_some() as i64,
        val(bl.first),
        bl.last.is_some() as i64,
        val(bl.last),
        raw(g.edges[0]),
        start(g.align[0]),
    ]);
    for (i, &ch) in kids.iter().enumerate() {
        let p = list.get(i)?;
        let (same, epoch) = arena.with(p.fragment, |f| (f.node == ch, f.key.1 == tree.epoch(ch)));
        a.extend([cold.has_patched(ch) as i64, same as i64, epoch as i64]);
    }
    let mut s = [0; 192];
    let mut op = k::gd_patch_begin(&a, &mut s).unwrap();
    if op == 0 {
        return None;
    }
    let mut dirty = [0; 8];
    for (slot, word) in dirty.iter_mut().zip(&s[40..48]) {
        *slot = *word as usize;
    }
    let input = patch_input(tree, kids, n, dense, &dirty[..s[24] as usize], a);
    let mut cells = vec![0; 34 + kids.len() * 4];
    if k::gd_patch_place(&input, &mut cells).unwrap() == 0 {
        return None;
    }
    let mut saved = SavedChildren(arena, [None; 32]);
    loop {
        let mut r = [0; 33];
        let i = s[30] as usize;
        let env = PatchEnv {
            ctx,
            s: style,
            geom: &g,
            cols: &cols,
            calc,
            pf,
            allow_block: cold.has_builtin(Solver::Block),
            allow_flex: cold.has_builtin(Solver::Flex),
            allow_leaf: cold.has_builtin_leaf(),
            rec_obs: cold.recording_obs(),
        };
        match op {
            1 => {}
            2 | 4 => {
                let space = arena.space(arena.with(list.get(i)?.fragment, |f| f.key.0));
                r[0] = optional(env.recover_col_w(kids[i], &space));
            }
            3 => {
                for (c, t) in cols.iter_mut().enumerate() {
                    if s[48 + c] == 3 {
                        let w = unit(s[80 + c]);
                        t.min = Breadth::Fixed(w);
                        t.max = Breadth::Fixed(w);
                        t.base = w;
                        t.limit = Some(w);
                    }
                }
                r[0] = raw(finalize_simple_tracks(
                    &mut cols,
                    unit(s[9]),
                    Some(basis),
                    g.limits[0][0],
                    g.limits[0][1],
                    g.align[0],
                ));
                for (c, t) in cols.iter_mut().enumerate() {
                    if s[48 + c] == 3 {
                        t.min = Breadth::Auto;
                        t.max = Breadth::Auto;
                    }
                    r[1 + c] = raw(t.base);
                }
            }
            5 => {
                r[0] = item_min_inline_upper(
                    tree,
                    kids[i],
                    &tree.node_info(kids[i]),
                    sp.env,
                    cold.leaf_memos,
                )?;
            }
            6 | 7 => {
                let ch = kids[i];
                let cs = tree.style(ch);
                let mv = resolve_signed_edges(&cs.margin, None, calc).ok()?;
                let exact =
                    exact_intrinsic_inline(tree, ch, sp.env, cold.leaf_memos, MAX_MIN_PROBE_DEPTH);
                r[..11].copy_from_slice(&[
                    val(exact.map(|x| x.0)),
                    val(exact.map(|x| x.1)),
                    raw(mv[3] + mv[1]),
                    cs.aspect_ratio.is_some() as i64,
                    cs.size[0].reads_basis(calc) as i64,
                    cs.min_size[0].reads_basis(calc) as i64,
                    cs.max_size[0].reads_basis(calc) as i64,
                    cs.padding.iter().any(|p| p.reads_basis(calc)) as i64,
                    cs.margin.contains(&LengthValue::Auto) as i64,
                    cs.margin.iter().any(|m| m.reads_basis(calc)) as i64,
                    exact.is_some() as i64,
                ]);
            }
            8 => {
                for (c, t) in cols.iter_mut().enumerate() {
                    t.start = s[144 + c];
                    t.base = unit(s[112 + c]);
                }
            }
            12 => {
                let (tr, cyclic) = Track::new(
                    i as i64,
                    (style.grid.rows.len(), style.grid.rows.get(i)),
                    &style.grid_container.auto_tracks[1],
                    g.basis[1],
                    calc,
                )
                .ok()?;
                r[..4].copy_from_slice(&[tag(tr.min), tag(tr.max), cyclic as i64, raw(tr.base)]);
            }
            18 => {
                let p = list.get(i)?;
                r[0] = raw(p.offset.y);
                r[1] = raw(arena.with(p.fragment, |f| f.overflow.y));
            }
            20 => list.shift_y_from(arena, i, unit(s[154])),
            31 => {
                let size = LayoutSize {
                    width: old.width,
                    height: unit(s[28]),
                };
                let proof = match s[19] {
                    0 => HeightProof::Definite,
                    1 => HeightProof::Measured,
                    _ => return None,
                };
                budget.charge(s[29] as u32);
                let f = Fragment {
                    node,
                    key: ctx.key.unwrap_or_default(),
                    size,
                    children: list,
                    baselines: Baselines {
                        first: (s[20] != 0).then(|| unit(s[21])),
                        last: (s[22] != 0).then(|| unit(s[23])),
                    },
                    padding: g.padding,
                    border: style.border,
                    overflow: border_box(size),
                    scroll: None,
                    proof,
                    provisional: ctx.provisional,
                    ..Default::default()
                };
                let id = if ctx.key.is_some() {
                    arena.insert(f)
                } else {
                    arena.insert_in_space(sp, info.deps, info.hints, info.epoch, f)
                };
                if let Some(ser) = serial {
                    cold.set_last_serial(ser);
                }
                return Some(id);
            }
            0 => return None,
            _ => {
                let ch = kids[i];
                let cell = cell_at(&cells, i);
                let (x, w) = env.col_area_x(cell.col_start, cell.col_end);
                let p = *list.get(i)?;
                let (key, sz, bls) = arena.with(p.fragment, |f| (f.key.0, f.size, f.baselines));
                let ci = tree.node_info(ch);
                let cs = ci.style;
                let leaf = ci.children.is_empty() && ci.has_leaf;
                match op {
                    9 | 13 | 14 | 15 | 22 | 23 => {
                        let space = arena.space(key);
                        let h = env.recover_row_h(ch, &space, w);
                        r[0] = optional(h);
                        if op != 22 {
                            let y = h.and_then(|v| env.recover_row_y(cs, leaf, w, v, p, sz));
                            r[1] = y.is_some() as i64;
                            r[2] = y.unwrap_or_default();
                        }
                    }
                    10 => {
                        let space = arena.space(key);
                        let static_pos = cs.position == Position::Static;
                        let ml = if static_pos {
                            resolve_lengths(cs.margin, [Some(w); 4], calc).ok()?[3]
                        } else {
                            None
                        };
                        r[..8].copy_from_slice(&[
                            env.item_eligible(ch, &ci).is_some() as i64,
                            space.percent_basis[0].is_some() as i64,
                            val(space.percent_basis[0]),
                            raw(w),
                            static_pos as i64,
                            val(ml),
                            raw(p.offset.x),
                            x,
                        ]);
                    }
                    11 => {
                        let space = arena.space(key);
                        let h = env.recover_row_h(ch, &space, w).unwrap_or(sz.height);
                        let (off, _) = env.expected_offset(cs, leaf, [(x, w), (0, h)], sz)?;
                        r[..4].copy_from_slice(&[
                            optional(env.recover_col_w(ch, &space)),
                            raw(w),
                            raw(off.x),
                            raw(p.offset.x),
                        ]);
                    }
                    16 | 17 | 24 | 25 => {
                        let h = if op == 25 {
                            env.recover_row_h(ch, &arena.space(key), w)
                        } else {
                            Some(LayoutUnit::ZERO)
                        };
                        let measured =
                            h.and_then(|_| env.item_eligible(ch, &ci))
                                .and_then(|(hk, il)| {
                                    env.measure_natural_height(
                                        ch, &ci, hk, il, x, w, p.fragment, cold, budget,
                                    )
                                });
                        if op == 25 {
                            r[..3].copy_from_slice(&[
                                measured.is_some() as i64,
                                val(measured.map(|m| m.0)),
                                val(h),
                            ]);
                            if let Some((_, Some((id, _, _)))) = measured {
                                arena.release(id);
                            }
                        } else {
                            let (height, pb) = measured?;
                            r[0] = raw(height);
                            let slot = if op == 24 { 0 } else { i - s[145] as usize };
                            saved.1[slot] = pb;
                        }
                    }
                    19 | 26 => {
                        let (hk, il) = env.item_eligible(ch, &ci)?;
                        let slot = if op == 26 { 0 } else { i - s[145] as usize };
                        let (id, size, ov, baseline, off, run, reused) = env.finalize_item(
                            i,
                            ch,
                            &ci,
                            hk,
                            il,
                            [(x, w), (s[149], unit(s[153]))],
                            p.fragment,
                            saved.1[slot].take(),
                            cold,
                            budget,
                        )?;
                        if !rect_fits_in_box(
                            ov,
                            off,
                            LayoutSize {
                                width: old.width,
                                height: unit(s[28]),
                            },
                        ) {
                            arena.release(id);
                            return None;
                        }
                        r[..5].copy_from_slice(&[
                            raw(size.height),
                            raw(sz.height),
                            (baseline == bls) as i64,
                            raw(off.y),
                            raw(p.offset.y),
                        ]);
                        env.record_child_obs(
                            cold,
                            serial,
                            ch,
                            cs.display,
                            cell,
                            s[150] != 0,
                            id,
                            run,
                            reused,
                        );
                        list.replace(
                            arena,
                            i,
                            PlacedChild {
                                offset: off,
                                fragment: id,
                            },
                        );
                        arena.release(id);
                    }
                    21 => {
                        let (_, oy) =
                            env.expected_offset(cs, leaf, [(x, w), (s[149], unit(s[153]))], sz)?;
                        r[..6].copy_from_slice(&[
                            oy,
                            raw(sz.height),
                            bls.first.is_some() as i64,
                            val(bls.first),
                            bls.last.is_some() as i64,
                            val(bls.last),
                        ]);
                    }
                    _ => unreachable!(),
                }
            }
        }
        op = k::gd_patch_step(op, &r, &cells, &mut s).unwrap();
    }
}

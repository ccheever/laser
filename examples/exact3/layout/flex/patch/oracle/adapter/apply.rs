fn p_apply(
    node: NodeKey,
    s: &BoxStyle,
    space: &ConstraintSpace,
    key: Option<(SpaceId, Epoch)>,
    info: &NodeInfo<'_>,
    kids: &[NodeKey],
    provisional: Option<EstimateRevision>,
    ctx: &StepContext<'_>,
    cold: &mut ColdContext<'_>,
    budget: &mut Budget,
    depth: u8,
    m: &ContainerMetrics,
    target_w: U,
    old_h: U,
    old_bl: Baselines,
    list: &mut ChildList,
    dirty: &[usize],
    prev_serial: Option<u64>,
) -> Option<FragmentId> {
    let d = p_line(
        s,
        kids,
        ctx,
        m,
        target_w,
        old_h,
        old_bl,
        list,
        dirty,
        prev_serial.is_some(),
        key.is_some(),
    );
    let mut q = [0; 576];
    let mut v = [0; 16];
    let mut loans = [None; 33];
    loop {
        flex_k::fx_p_step(&d, &v, &mut q).unwrap();
        if q[0] <= 1 {
            assert!(loans.iter().all(Option::is_none));
            if q[0] == 0 {
                return None;
            }
            if q[5] != 0 {
                list.shift_y_from(ctx.arena, q[12] as usize, u(q[5]));
            }
            budget.charge(q[573]);
            let size = LayoutSize {
                width: target_w,
                height: u(q[6]),
            };
            let frag = Fragment {
                node,
                key: key.unwrap_or_default(),
                size,
                overflow: LayoutRect {
                    width: size.width,
                    height: size.height,
                    ..Default::default()
                },
                proof: HeightProof::Measured,
                padding: outer(m.c_pad),
                border: m.c_border,
                baselines: Baselines {
                    first: (q[7] != 0).then_some(u(q[8])),
                    last: (q[9] != 0).then_some(u(q[10])),
                },
                children: core::mem::take(list),
                provisional,
                ..Default::default()
            };
            let id = if q[575] != 0 {
                ctx.arena.insert(frag)
            } else {
                ctx.arena
                    .insert_in_space(space, info.deps, info.hints, info.epoch, frag)
            };
            if q[574] != 0 {
                cold.set_last_serial(prev_serial.unwrap());
            }
            return Some(id);
        }
        if q[0] == 9 {
            continue;
        }
        let slot = q[15] as usize;
        if q[0] == 5 {
            ctx.arena.release(loans[slot].take().unwrap());
            continue;
        }
        let i = q[1] as usize;
        let ch = kids[i];
        let old = *list.get(i).unwrap();
        match q[0] {
            2 => {
                let r = simple_min_content_width(ctx.tree, ch, space.env, cold.leaf_memos, 4);
                v[0] = r.is_some() as u32;
                v[1] = raw(r);
            }
            3 | 4 => {
                let c = ctx.tree.node_info(ch);
                let mut req =
                    super::support::unpack_space(&q[16..34], Writing::default(), space.env);
                if slot != 0 {
                    let prior = ctx.arena.with(old.fragment, |f| ctx.arena.space(f.key.0));
                    req = ConstraintSpace {
                        available: req.available,
                        fixed: req.fixed,
                        ..prior
                    };
                }
                let mut run = 0;
                let id = if q[0] == 3 {
                    cold.lookup_cached(
                        ctx.arena,
                        ch,
                        p_solver(q[3]),
                        &req,
                        c.deps,
                        c.hints,
                        c.epoch,
                    )
                } else {
                    let r = solve_child_container(
                        ch,
                        c.style.display,
                        &req,
                        provisional,
                        ctx,
                        cold,
                        Some(old.fragment),
                        budget,
                        depth,
                        false,
                    );
                    run = cold.last_serial();
                    r
                };
                assert!(loans[slot].is_none());
                loans[slot] = id;
                v = p_reply(ctx, ch, id, run);
            }
            6 | 7 => {
                let offset = LayoutPoint {
                    x: old.offset.x,
                    y: u(q[13]),
                };
                if q[0] == 7 {
                    list.replace(
                        ctx.arena,
                        i,
                        PlacedChild {
                            fragment: old.fragment,
                            offset,
                        },
                    );
                    continue;
                }
                let fragment = loans[slot].take().unwrap();
                if q[14] != 0 {
                    let k = 43 + 16 * slot;
                    let run = p_serial(q[k + 14], q[k + 15]);
                    cold.record_obs(ColdObs {
                        parent: node,
                        parent_solver: Solver::Flex,
                        parent_run: prev_serial.unwrap(),
                        child: ch,
                        child_solver: p_solver(q[3]),
                        child_run: (run != 0).then_some(run),
                        fragment,
                        space: ctx.arena.with(fragment, |f| f.key.0),
                        ineligible: q[14] == 2,
                        measure_unconstrained_block: false,
                        intrinsic_sizes: None,
                    });
                }
                list.replace(ctx.arena, i, PlacedChild { fragment, offset });
                ctx.arena.release(fragment);
            }
            _ => unreachable!(),
        }
    }
}

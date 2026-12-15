    let tree = ctx.tree;
    for &ch in kids {
        let cinfo = tree.node_info(ch);
        let cs = cinfo.style;
        let d = abs_input(
            tree,
            ch,
            &cinfo,
            parent,
            parent_size,
            parent_border,
            cold,
            placed.len(),
            bounds,
        );
        let mut v = [0; 29];
        let mut q = [0; 48];
        let mut held = None;
        loop {
            flex_k::fx_s_abs(&d, &v, &mut q).unwrap();
            let space = super::support::unpack_space(&q[1..], Writing::default(), env);
            let solver = [Solver::Block, Solver::Flex, Solver::Grid][q[44] as usize];
            let slot = q[43] as usize;
            match q[0] {
                0 => return None,
                1 => break,
                2 => {
                    let src = tree.leaf_source(ch).flatten()?;
                    let known =
                        core::array::from_fn(|a| (q[21] & (1 << a) != 0).then_some(u(q[19 + a])));
                    abs_measure(
                        &mut v,
                        q[22] as usize,
                        measure_leaf_cached(tree, ch, src.as_ref(), env, known, cold.leaf_memos),
                    );
                }
                3..=5 => {
                    let tag = q[0];
                    held = match tag {
                        3 => ctx.arena.reuse_child_if_matches(
                            cold.prev.unwrap(),
                            slot,
                            ch,
                            cinfo.epoch,
                            &space,
                            cinfo.deps,
                            cinfo.hints,
                        ),
                        4 => cold.lookup_cached(
                            ctx.arena,
                            ch,
                            solver,
                            &space,
                            cinfo.deps,
                            cinfo.hints,
                            cinfo.epoch,
                        ),
                        _ => {
                            let prev = cold
                                .prev
                                .and_then(|id| ctx.arena.prev_child_at(id, slot, ch))
                                .map(|p| p.0);
                            solve_child_container(
                                ch,
                                cs.display,
                                &space,
                                provisional,
                                ctx,
                                cold,
                                prev,
                                budget,
                                depth,
                                false,
                            )
                        }
                    };
                    v[(tag - 3) as usize] = if held.is_some() { 1 } else { 2 };
                    if let Some(id) = held {
                        let (size, ov, _, _, empty) = prebuilt_info(ctx.arena, id, cs);
                        abs_answer(&mut v, size, ov, empty, Some(cold.last_serial()));
                    }
                }
                6 => {
                    ctx.arena.release(held.unwrap());
                    return None;
                }
                7 | 8 => {
                    let size = LayoutSize {
                        width: u(q[23]),
                        height: u(q[24]),
                    };
                    let offset = LayoutPoint {
                        x: u(q[32]),
                        y: u(q[33]),
                    };
                    let id = if q[0] == 7 {
                        held.unwrap()
                    } else {
                        let b = (q[26] != 0).then_some(u(q[25]));
                        ctx.arena.insert_leaf_in_space(
                            &space,
                            cinfo.deps,
                            cinfo.hints,
                            cinfo.epoch,
                            ch,
                            size,
                            read_sides(&q[28..]),
                            cs.border,
                            Baselines { first: b, last: b },
                            (q[47] != 0).then_some(ZERO),
                            read_proof(q[27]),
                        )
                    };
                    if q[45] != 0 {
                        let space = ctx.arena.with(id, |f| f.key.0);
                        let run = match q[45] {
                            1 => Some(cold.alloc_serial()),
                            2 => Some(cold.last_serial()),
                            _ => None,
                        };
                        cold.record_obs(ColdObs {
                            parent: parent_node,
                            parent_solver: Solver::Flex,
                            parent_run,
                            child: ch,
                            child_solver: solver,
                            child_run: run,
                            fragment: id,
                            space,
                            ineligible: q[46] != 0,
                            measure_unconstrained_block: false,
                            intrinsic_sizes: None,
                        });
                    }
                    placed.push_retained(
                        ctx.arena,
                        PlacedChild {
                            offset,
                            fragment: id,
                        },
                    );
                    bounds.fx_update(
                        core::array::from_fn(|i| {
                            q[34 + 2 * i] as i64 | ((q[35 + 2 * i] as i64) << 32)
                        }),
                        q[42],
                    );
                    break;
                }
                _ => unreachable!(),
            }
        }
    }
    Some(())

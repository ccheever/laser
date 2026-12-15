    let mut d = abs_parent(s, space, ctx.tree, abs_count, cold, key.is_some());
    let mut q = [0; 33];
    flex_k::fx_s_abs_root(&d, &mut q).unwrap();
    if q[0] != 1 {
        return None;
    }
    let serial = if q[16] != 0 { cold.alloc_serial() } else { 0 };
    let size = LayoutSize {
        width: u(q[1]),
        height: u(q[2]),
    };
    let mut placed = ChildList::with_hint(q[15] as usize);
    let mut bounds = ScrollContent::default();
    place_simple_abs_children(
        node,
        serial,
        s,
        space.env,
        size,
        read_sides(&q[3..]),
        kids,
        provisional,
        ctx,
        cold,
        budget,
        depth,
        &mut placed,
        &mut bounds,
    )?;
    d[102] = 1;
    d[104..112].copy_from_slice(&abs_bounds(&bounds));
    flex_k::fx_s_abs_root(&d, &mut q).unwrap();
    assert_eq!(q[0], 2);
    budget.charge(q[17]);
    #[cfg(debug_assertions)]
    {
        budget.layout_work.child_questions += q[15];
    }
    let f = Fragment {
        node,
        key: key.unwrap_or_default(),
        size,
        overflow: read_rect(&q[29..]),
        scroll: (q[20] != 0).then(|| {
            Box::new(ScrollGeometry {
                port: read_rect(&q[21..]),
                overflow: read_rect(&q[25..]),
            })
        }),
        proof: read_proof(q[19]),
        padding: read_sides(&q[7..]),
        border: read_sides(&q[11..]),
        children: placed,
        provisional,
        ..Default::default()
    };
    let id = if q[18] != 0 {
        ctx.arena.insert(f)
    } else {
        ctx.arena.insert_in_space(
            space,
            ctx.tree.deps(node),
            ctx.tree.hints(node),
            ctx.tree.epoch(node),
            f,
        )
    };
    if q[16] != 0 {
        cold.set_last_serial(serial);
    }
    Some(id)

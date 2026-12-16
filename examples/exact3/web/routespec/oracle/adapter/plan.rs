fn routes(plan: &exact_plan::Plan, p: &mut Packet) {
    for (i, r) in plan.routes.iter().enumerate() {
        let pages = plan.route_static_pages(r);
        p.row(
            1,
            i as u32,
            r.parent.and_then(|v| v.0.checked_add(1)).unwrap_or(0),
            r.tab as u32
                + 2 * r.notfound as u32
                + 4 * r.presentation as u32
                + 16 * pages.is_some() as u32,
            plan.str(r.name),
            plan.str(r.pattern),
            // Reserve a nonempty third span for the one parent whose
            // one-based index would overflow the numeric column.
            if r.parent.is_some_and(|v| v.0 == u32::MAX) {
                &[1]
            } else {
                &[]
            },
        );
        for page in pages.into_iter().flatten() {
            p.named(9, i as u32, &page)
        }
    }
    for q in &plan.query_params {
        p.named(4, 0, plan.str(q.name))
    }
}

fn pack_plan(plan: &Plan, reached: Option<&[u32]>) -> Packet {
    let mut p = Packet::default();
    p.simple(
        0,
        (!plan.route_splits.is_empty()) as u32,
        crate::route_window::enabled(plan) as u32,
        reached
            .and_then(|_| plan.route_hold_slot())
            .map_or(0, |id| id.0 + 1),
    );
    routes(plan, &mut p);
    for q in &plan.route_params {
        p.row(
            2 + q.is_query as u32,
            q.route.0,
            q.kind as u32,
            q.required as u32 + 2 * q.identity as u32,
            plan.str(q.name),
            plan.str(q.default_value),
            plan.str(q.enum_values).as_bytes(),
        )
    }
    for r in &plan.redirects {
        p.row(
            6,
            r.to_route.0,
            r.status as u32,
            0,
            plan.str(r.from_pattern),
            plan.str(r.param_map),
            &[],
        )
    }
    for (i, s) in plan.slots.iter().enumerate() {
        p.named(8, i as u32, plan.str(s.name))
    }
    for g in &plan.route_guards {
        let (expr, failed, resources) = if reached.is_some() {
            let expr = crate::expr::expr(plan, g.predicate);
            let ids = plan
                .route_guard_resources(g)
                .into_iter()
                .flat_map(u32::to_le_bytes)
                .collect::<Vec<_>>();
            let failed = expr.is_err();
            (expr.unwrap_or_else(|e| e), failed, ids)
        } else {
            (String::new(), false, vec![])
        };
        p.row(
            7,
            g.route.0,
            g.redirect_to.0,
            failed as u32,
            plan.str(g.slot_name),
            &expr,
            &resources,
        )
    }
    for &id in reached.into_iter().flatten() {
        p.simple(10, id, 0, 0)
    }
    p
}

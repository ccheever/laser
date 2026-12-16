fn parameter(p: &ParamSpec, tag: u32, id: u32, packet: &mut Packet) {
    let kind = match &p.ty {
        ParamType::Text => 0,
        ParamType::SafeUint => 1,
        ParamType::SafeInt => 2,
        ParamType::Bool => 3,
        ParamType::Enum(_) => 4,
    };
    packet.row(
        tag,
        id,
        kind,
        p.required as u32 + 2 * p.identity as u32,
        &p.name,
        &p.default_value,
        &[],
    );
    if let ParamType::Enum(items) = &p.ty {
        for item in items {
            packet.named(13, id, item)
        }
    }
}

fn pack_spec(s: &CodecSpec) -> Packet {
    let mut p = Packet::default();
    p.simple(0, s.has_splits as u32, s.has_open_window as u32, 0);
    for (i, r) in s.routes.iter().enumerate() {
        let id = i as u32;
        p.row(
            1,
            id,
            r.parent.and_then(|v| v.checked_add(1)).unwrap_or(0),
            r.tab as u32
                + 2 * r.notfound as u32
                + 4 * r.presentation as u32
                + 16 * r.static_pages.is_some() as u32,
            &r.name,
            &r.pattern,
            // Reserve a nonempty third span for the one parent whose
            // one-based index would overflow the numeric column.
            if r.parent.is_some_and(|v| v == u32::MAX) {
                &[1]
            } else {
                &[]
            },
        );
        for item in &r.path_params {
            parameter(item, 2, id, &mut p);
        }
        for item in &r.query_params {
            parameter(item, 3, id, &mut p);
        }
        for page in r.static_pages.iter().flatten() {
            p.named(9, id, page);
        }
    }
    for q in &s.shared_queries {
        p.named(4, 0, q);
    }
    for q in &s.identity_queries {
        p.named(5, 0, q);
    }
    for (i, r) in s.redirects.iter().enumerate() {
        p.row(
            6,
            i as u32,
            r.status.into(),
            0,
            &r.from_pattern,
            &r.to_route,
            &[],
        );
        for (a, b) in &r.param_map {
            p.row(11, i as u32, 0, 0, a, b, &[]);
        }
    }
    for g in &s.guards {
        let slot = if let GuardExpr::StateSlot { slot } = g.allow {
            slot as u32
        } else {
            0
        };
        p.row(12, slot, g.status as u32, 0, &g.route, &g.redirect_to, &[]);
    }
    p
}

fn pack_expr(root: &GuardExpr) -> Packet {
    let mut p = Packet::default();
    let mut pending = vec![root];
    while let Some(g) = pending.pop() {
        use GuardExpr::*;
        match g {
            ParamEq { name, value } => p.row(15, 0, 0, 0, name, value, &[]),
            ParamNe { name, value } => p.row(15, 1, 0, 0, name, value, &[]),
            QueryEq { name, value } => p.row(15, 2, 0, 0, name, value, &[]),
            QueryNe { name, value } => p.row(15, 3, 0, 0, name, value, &[]),
            QueryPresent { name } => p.row(15, 4, 0, 0, name, "", &[]),
            StateSlot { slot } => p.simple(15, 5, *slot as u32, (*slot as u64 >> 32) as u32),
            Not(inner) => {
                p.simple(15, 6, 1, 0);
                pending.push(inner)
            }
            And(items) | Or(items) => {
                p.simple(
                    15,
                    if matches!(g, And(_)) { 7 } else { 8 },
                    items.len() as u32,
                    0,
                );
                pending.extend(items.iter().rev());
            }
        }
    }
    p
}

fn declarations(plan: &Plan, rows: &[exact_location::Declared], params: &[&str], queries: &[&str]) {
    let mut dst = Packet::default();
    let mut domains = Packet::default();
    let mut position = 0;
    for (i, r) in rows.iter().enumerate() {
        let id = i as u32;
        dst.row(
            1,
            id,
            r.parent
                .and_then(|p| (p as u32).checked_add(1))
                .unwrap_or(0),
            r.tab as u32 + 2 * r.notfound as u32 + 16 * r.pages.is_some() as u32,
            r.name,
            r.pattern,
            if r.parent == Some(u32::MAX as usize) {
                &[1]
            } else {
                &[]
            },
        );
        if let Some(items) = plan.route_static_pages(&plan.routes[i]) {
            if !r.notfound {
                domains.row(1, id, position, 16, r.name, "", &[])
            }
            for item in items {
                dst.named(9, id, &item);
                if !r.notfound {
                    domains.named(9, id, &item)
                }
            }
        }
        if !r.notfound {
            position += 1
        }
    }
    save(7, location_input(plan), dst.0);
    save(10, location_input(plan), domains.0);
    save(
        13,
        location_input(plan),
        serde_json::to_vec(params).unwrap(),
    );
    save(
        14,
        location_input(plan),
        serde_json::to_vec(queries).unwrap(),
    );
}
fn parameters(plan: &exact_plan::Plan, rows: &[Vec<exact_location::Param>]) {
    let mut dst = Packet::default();
    for (i, list) in rows.iter().enumerate() {
        let id = i as u32;
        dst.simple(1, id, 0, 0);
        let mut query = 0;
        for param in list {
            assert!(matches!(param.kind, exact_location::Kind::Text));
            if param.required {
                let pattern = plan.str(plan.routes[i].pattern);
                let off = param.name.as_ptr() as usize - pattern.as_ptr() as usize;
                dst.row(2, id, off as u32, 1, param.name, "", &[])
            } else {
                dst.row(3, id, query, 0, param.name, "", &[]);
                query += 1
            }
        }
    }
    save(8, location_input(plan), dst.0)
}
fn selected(
    plan: &exact_plan::Plan,
    rows: &[exact_location::Route],
    params: &[Vec<exact_location::Param>],
) {
    let mut dst = Packet::default();
    for r in rows {
        let i = plan
            .routes
            .iter()
            .position(|q| plan.str(q.name) == r.name)
            .unwrap();
        let parent = r.parent.map_or(0, |p| {
            plan.routes
                .iter()
                .position(|q| plan.str(q.name) == p)
                .unwrap() as u32
                + 1
        });
        assert!(std::ptr::eq(r.params, params[i].as_slice()));
        assert!(r.contexts.is_empty() && r.outlets.is_empty() && r.default_context.is_none());
        assert_eq!(r.presentation, exact_location::Presentation::Column);
        dst.row(
            1,
            i as u32,
            parent,
            (r.places.len() - 1) as u32,
            r.name,
            r.pattern,
            r.parent.unwrap_or(r.name).as_bytes(),
        )
    }
    save(9, location_input(plan), dst.0)
}

#[test]
fn routespec_static() {
    let raw = contract::compile(
        r#"routes nav
  home "/" render=build
  article "/articles/:slug" render=build pages=["intro", "guide"]
  empty "/empty/:slug" render=build pages=[]
  notfound render=build
component App
  view
    text "Site"
"#,
    )
    .unwrap();
    let plan = Plan::new(&raw);
    let _ = declared_rows(&plan);
    let params = location_params(&raw);
    let _ = location_rows(&raw, &params);
}

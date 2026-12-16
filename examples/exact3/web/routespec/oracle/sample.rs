fn sample(s: &CodecSpec) {
    save(0, pack_spec(s), emit_codec(s));
    save(
        1,
        pack_spec(s),
        serde_json::to_vec(&s.param_names()).unwrap(),
    );
    save(
        2,
        pack_spec(s),
        serde_json::to_vec(&s.all_query_names()).unwrap(),
    );
    save(
        3,
        pack_spec(s),
        [s.needs_encoder() as u8
            + 2 * s.has_route_scoped_queries() as u8
            + 4 * s.has_typed_params() as u8],
    );
}
#[test]
fn routespec_samples() {
    use exact_plan::RoutePresentation::*;
    let mut s = rich_codec_spec();
    sample(&s);
    let mut exprs = vec![
        s.guards[0].allow.clone(),
        GuardExpr::Or(vec![]),
        GuardExpr::And(vec![]),
        GuardExpr::StateSlot { slot: 123 },
        GuardExpr::StateSlot { slot: usize::MAX },
        GuardExpr::StateSlot { slot: u32::MAX as usize + 1 },
        GuardExpr::ParamEq {
            name: "ü".into(),
            value: "</script>".into(),
        },
        GuardExpr::Not(Box::new(GuardExpr::QueryNe {
            name: "role".into(),
            value: "staff".into(),
        })),
    ];
    exprs.push(GuardExpr::Or(exprs.clone()));
    for e in exprs {
        save(4, pack_expr(&e), e.emit_js());
    }
    sample(&CodecSpec::default());
    s.routes[0].tab = true;
    s.routes[3].tab = true;
    let mut unscoped = s.clone();
    for r in &mut unscoped.routes {
        r.query_params.clear();
    }
    sample(&unscoped);
    s.routes[1].query_params[0].required = true;
    s.routes[1].query_params[1].identity = true;
    s.routes[1].query_params[1].default_value = "edit".into();
    s.routes[1].static_pages = Some(vec!["x".into(), "z".into()]);
    s.routes[1].presentation = Sheet;
    s.routes[2].presentation = FullScreen;
    s.routes[3].presentation = ModalOnCompact;
    s.routes[2].pattern = "/café/<a>/./more/:section".into();
    s.routes[2].name = "x-->\u{2028}\u{2029}".into();
    s.identity_queries.push("mode".into());
    s.shared_queries = vec!["q".into(), "tab".into(), "q".into()];
    s.has_splits = true;
    s.redirects.push(s.redirects[0].clone());
    s.routes[1].query_params[1].ty =
        ParamType::Enum(vec!["edit".into(), "a,b".into(), String::new()]);
    sample(&s);
    s.routes[2].notfound = true;
    sample(&s);
    s.routes.truncate(1);
    s.redirects.clear();
    s.guards.clear();
    s.routes[0].query_params.clear();
    s.identity_queries.clear();
    sample(&s);
    s.shared_queries.clear();
    sample(&s);
    s.routes[0].pattern = "/:x//:x/:last/".into();
    sample(&s);
    s.routes[0].pattern = "/plain".into();
    s.has_open_window = true;
    sample(&s);
    s.routes[0].notfound = true;
    sample(&s);
}

#[test]
fn routespec_settlement() {
    let mut raw = contract::compile(GUARD_SOURCE).unwrap();
    let resources = exact_plan::StrId(raw.strings.len() as u32);
    raw.strings.push("0,13,4294967295");
    raw.route_guards[0].resources = resources;
    raw.route_guards[0].hold_slot = Some(exact_plan::SlotsId(2));
    raw.route_guards.push(raw.route_guards[0].clone());
    let mut invalid = raw.route_guards[0].clone();
    invalid.redirect_to = exact_plan::RoutesId(u32::MAX);
    raw.route_guards.push(invalid);
    let mut other = raw.route_guards[0].clone();
    other.route = exact_plan::RoutesId(0);
    raw.route_guards.push(other);
    let plan = Plan::new(&raw);
    for ids in [&[0, 2, 5][..], &[0, 5][..]] {
        emit_guards(&plan, ids).unwrap();
    }
}

#[test]
fn routespec_ancestors() {
    let mut spec = CodecSpec::default();
    for (name, pattern, tab, parent) in [
        ("t", "/a", true, None),
        ("t", "/b/:x", true, None),
        ("u", "/u", true, None),
        ("c", "/c", false, Some(1)),
    ] {
        spec.routes.push(RouteSpec {
            name: name.into(),
            pattern: pattern.into(),
            parent,
            tab,
            notfound: false,
            presentation: exact_plan::RoutePresentation::Push,
            path_params: if pattern.contains(':') {
                vec![ParamSpec {
                    name: "x".into(),
                    ty: ParamType::Text,
                    required: true,
                    identity: true,
                    default_value: String::new(),
                }]
            } else {
                vec![]
            },
            query_params: vec![],
            static_pages: None,
        });
    }
    sample(&spec);
    spec.routes[1].tab = false;
    sample(&spec);
    for parent in [Some(3), Some(u32::MAX - 1), Some(u32::MAX)] {
        spec.routes[3].parent = parent;
        for split in [false, true] {
            spec.has_splits = split;
            sample(&spec);
        }
    }
}

#[test]
fn routespec_empty_variants() {
    use exact_plan::{RouteParamKind, RouteParamsRow, RoutesId, StrId};
    let mut raw = contract::compile(GUARD_SOURCE).unwrap();
    let values = StrId(raw.strings.len() as u32);
    raw.strings.push(",x,,x,");
    raw.route_params.push(RouteParamsRow {
        route: RoutesId(0),
        name: values,
        is_query: true,
        required: false,
        identity: true,
        kind: RouteParamKind::Enum,
        default_value: values,
        enum_values: values,
    });
    let _ = CodecSpec::from_plan(&Plan::new(&raw));
}

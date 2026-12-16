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
    // The nearest tab ancestor is not a context (it has a path
    // parameter); its own parent is, so Rust climbs past it.
    let mut climb = spec.clone();
    climb.routes[1].name = "w".into();
    climb.routes[1].tab = true;
    climb.routes[1].parent = Some(0);
    climb.routes[3].parent = Some(1);
    climb.has_splits = false;
    sample(&climb);
    // Without a parent above it the climb ends with no defaultContext.
    climb.routes[1].parent = None;
    sample(&climb);
    // Segments the canonicalizer keeps raw ('[', ']', '!') or escapes.
    climb.routes[2].pattern = "/a]b/[c/d!e f/g\"h/i\\j".into();
    sample(&climb);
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

// Plan shapes the fixtures do not reach: encoder decided by tab count
// alone, by a guard alone, guards whose route, target or slot is
// missing, several redirects with mappings, distinct identity queries
// and declared static pages. The instrumented from_plan,
// plan_needs_encoder, emit_guards and location projections record them.
#[test]
fn routespec_plan_variants() {
    use exact_plan::{RedirectsRow, RouteParamKind, RouteParamsRow, RoutesId, StrId};
    let base = contract::compile(GUARD_SOURCE).unwrap();
    let text = |raw: &mut exact_plan::Plan, s: &str| {
        let id = StrId(raw.strings.len() as u32);
        raw.strings.push(s.to_owned().leak());
        id
    };
    let record = |raw: &exact_plan::Plan| {
        let plan = Plan::new(raw);
        let _ = CodecSpec::from_plan(&plan);
        let _ = plan_needs_encoder(&plan);
        let _ = emit_guards(&plan, &[0, 1, 2]);
        let _ = crate::routes::declared_rows(&plan);
        let params = crate::routes::location_params(raw);
        let _ = crate::routes::location_rows(raw, &params);
    };
    // Static routes only, with 0 to 3 tabs and a notfound tab.
    for tabs in 0..4usize {
        for notfound_tab in [false, true] {
            let mut raw = base.clone();
            raw.route_guards.clear();
            raw.route_params.clear();
            raw.query_params.clear();
            raw.redirects.clear();
            let template = raw.routes[0].clone();
            raw.routes.clear();
            for i in 0..4usize {
                let mut r = template.clone();
                r.name = text(&mut raw, &format!("r{i}"));
                r.pattern = text(&mut raw, &format!("/r{i}"));
                r.parent = None;
                r.tab = i < tabs || (notfound_tab && i == 3);
                r.notfound = notfound_tab && i == 3;
                raw.routes.push(r);
            }
            record(&raw);
            // The same with one guard only.
            let mut guarded = raw.clone();
            let mut g = base.route_guards[0].clone();
            g.route = RoutesId(1);
            g.redirect_to = RoutesId(0);
            guarded.route_guards.push(g);
            record(&guarded);
        }
    }
    // Guards with a missing route, target or slot are dropped by from_plan.
    for (route, target, slot) in [(9, 0, None), (1, 9, None), (1, 0, Some("missing"))] {
        let mut raw = base.clone();
        let mut g = raw.route_guards[0].clone();
        g.route = RoutesId(route);
        g.redirect_to = RoutesId(target);
        if let Some(name) = slot {
            g.slot_name = text(&mut raw, name);
        }
        raw.route_guards.insert(0, g);
        record(&raw);
    }
    // Several redirects, one to a missing route, with mappings, and
    // distinct identity and plain query parameters on two routes.
    let mut raw = base.clone();
    for (i, (to, map)) in [(0, "a=b,c=d"), (9, "x=y"), (2, "=e,f=,g,h=i=j,"), (1, "")]
        .into_iter()
        .enumerate()
    {
        let from = text(&mut raw, &format!("/old{i}/:a"));
        let param_map = text(&mut raw, map);
        raw.redirects.push(RedirectsRow {
            from_pattern: from,
            to_route: RoutesId(to),
            param_map,
            status: 301 + i as u32,
        });
    }
    for (route, name, identity) in [(0, "p", true), (1, "q", true), (0, "r", false), (1, "p", true)] {
        let name = text(&mut raw, name);
        let empty = text(&mut raw, "");
        raw.route_params.push(RouteParamsRow {
            route: RoutesId(route),
            name,
            is_query: true,
            required: false,
            identity,
            kind: RouteParamKind::Text,
            default_value: empty,
            enum_values: empty,
        });
    }
    record(&raw);
    // Guard holds and `next`: settled guards with no hold slot and with
    // hold slot 0; `next` only on a route that is not the target, or only
    // as a shared query; two guarded routes with the same name.
    for variant in 0..6 {
        let mut raw = base.clone();
        let resources = text(&mut raw, "0,1");
        raw.route_guards[0].resources = resources;
        raw.route_guards[0].hold_slot = match variant {
            0 => None,
            1 => Some(exact_plan::SlotsId(0)),
            _ => Some(exact_plan::SlotsId(1)),
        };
        let target = raw.route_guards[0].redirect_to.0;
        if variant >= 2 {
            // Remove every `next`: the target's own and the shared one.
            let renamed = text(&mut raw, "nextx");
            for p in raw.route_params.iter_mut() {
                if p.route.0 == target {
                    p.name = renamed;
                }
            }
            let shared: Vec<_> = raw.query_params.iter().map(|q| raw.str(q.name) == "next").collect();
            let mut keep = shared.iter().map(|n| !n);
            raw.query_params.retain(|_| keep.next().unwrap());
        }
        if variant == 3 {
            let name = text(&mut raw, "next");
            let empty = text(&mut raw, "");
            raw.route_params.push(RouteParamsRow {
                route: RoutesId((target + 1) % raw.routes.len() as u32),
                name,
                is_query: true,
                required: false,
                identity: false,
                kind: RouteParamKind::Text,
                default_value: empty,
                enum_values: empty,
            });
        }
        if variant == 4 {
            let name = text(&mut raw, "next");
            raw.query_params.push(exact_plan::QueryParamsRow { name });
        }
        if variant == 5 {
            let mut twin = raw.routes[raw.route_guards[0].route.0 as usize].clone();
            twin.pattern = text(&mut raw, "/twin");
            raw.routes.push(twin);
            let mut g = raw.route_guards[0].clone();
            g.route = RoutesId(raw.routes.len() as u32 - 1);
            raw.route_guards.push(g);
        }
        let plan = Plan::new(&raw);
        for reached in [&[][..], &[0][..], &[1, 0][..], &[0, 1, 2][..]] {
            let _ = emit_guards(&plan, reached);
        }
        if variant == 2 {
            // Rust locates the hold slot by binary search over the
            // reached list as given: every list up to length 4 over slots
            // 0 to 3, unsorted and repeated ones included.
            for len in 1..=4u32 {
                for code in 0..4u32.pow(len) {
                    let reached: Vec<u32> = (0..len).map(|k| code / 4u32.pow(k) % 4).collect();
                    let _ = emit_guards(&plan, &reached);
                }
            }
        }
        if variant == 5 {
            // Duplicate route names: the location projection's capture
            // hook pairs rows with parameters by name, so record the codec.
            let _ = CodecSpec::from_plan(&plan);
            let _ = plan_needs_encoder(&plan);
        } else {
            record(&raw);
        }
    }
    // Declared static pages, empty and non-empty.
    let pages = contract::compile(
        r#"routes nav:
  home "/" render=build
  article "/articles/:slug" render=build pages=["intro", "guide"]
  empty "/empty/:slug" render=build pages=[]
  notfound render=build
component App:
  state count = 0
  action inc:
    count = count + 1
  view:
    column:
      text(top(nav).url)
      button("inc", press=inc)
"#,
    );
    match pages {
        Ok(raw) => record(&raw),
        Err(e) => panic!("static pages source: {e:?}"),
    }
}

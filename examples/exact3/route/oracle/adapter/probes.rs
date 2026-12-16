// Run the same expressions against stock Rust and the integrated adapter.
// Each adapter probe runs again with one entry returning before it reaches K.
use exact_route::*;
#[test]
fn forwarding() {
    let mut log = String::new();
    macro_rules! probe {
        ($name:literal, $call:expr) => {{
            #[cfg(route_trace)]
            trace_begin("");
            let result = $call;
            #[cfg(route_trace)]
            assert!(trace_end(), "K skipped by {}", $name);
            log.push_str(&format!("{} {result:?}\n", $name));
            #[cfg(route_trace)]
            {
                trace_begin($name);
                let bypass = $call;
                assert!(!trace_end(), "early return missed {}", $name);
                assert_eq!(format!("{bypass:?}"), format!("{result:?}"), "{}", $name);
            }
        }};
    }
    let a = "/a/../b?x=y#z";
    let t:Table=serde_json::from_str(r#"{"routes":[{"name":"home","pattern":"/","parent":null,"tab":true,"notfound":false},{"name":"item","pattern":"/:id","parent":0,"tab":false,"notfound":false}]}"#).unwrap();
    let r = Router::launch(&t, a).0;
    let e = top(&r).unwrap();
    let ix = t.pattern_index(|| {});
    let c = CheckedTable::new(t.clone(), true).unwrap();
    let mut p = Params::new();
    let g = ViewportGeometry::new(800, false);
    let w = WidthClass::Regular;
    let s = SplitSpec {
        route: 0,
        width: 30,
        min_width: 500,
    };
    let rows = project_stacks(&t, &r, &[]);
    probe!("canonical", canonical(a));
    probe!("location_of", location_of(a));
    probe!("fragment_of", fragment_of(a));
    probe!("fragment_id", fragment_id(a));
    probe!("encode_uri_component", encode_uri_component(a));
    probe!("encode_route_segment", encode_route_segment(a));
    probe!(
        "protocol_location_of",
        protocol_location_of("ex:test", "ex", "/go?x=%s")
    );
    probe!("search_param", search_param(e, "x"));
    probe!("Entry.location", e.location());
    probe!("Params.insert", p.insert("id".into(), "b".into()));
    probe!("Params.get", p.get("id"));
    probe!("PatternIndex.lookup", ix.lookup(a, || {}));
    probe!("Table.param_names", t.param_names());
    probe!("Table.tab_names", t.tab_names());
    probe!("Table.check", t.check());
    probe!("Table.matches", t.matches(a));
    probe!("Table.matches_pattern", t.matches_pattern(a));
    probe!("Table.chain", t.chain(a));
    probe!("Table.path", t.path("item", &["b"]));
    probe!("Table.pattern_index", t.pattern_index(|| {}).fallback());
    probe!("Table.pattern_indices", t.pattern_indices([a], || {}));
    probe!(
        "CheckedTable.new",
        CheckedTable::new(t.clone(), true).is_ok()
    );
    probe!(
        "CheckedTable.observed",
        CheckedTable::observed(t.clone(), true, Default::default()).is_ok()
    );
    probe!("CheckedTable.matches", c.matches(a));
    probe!("CheckedTable.matches_pattern", c.matches_pattern(a));
    probe!("CheckedTable.index_named", c.index_named("item"));
    probe!("CheckedTable.launch", c.launch(a, false));
    probe!("Router.launch", Router::launch(&t, a));
    probe!("Router.launch_rooted", Router::launch_rooted(&t, a));
    probe!("root", root(&t, r.clone(), a));
    probe!("open", open(&t, r.clone(), a));
    probe!("push", push(&t, r.clone(), a));
    probe!("replace", replace(&t, r.clone(), a));
    probe!("reset", reset(&t, r.clone(), a));
    probe!("select", select(&t, r.clone(), "home"));
    probe!("go", go(&t, r.clone(), a));
    probe!("replace_entity", replace_entity(&t, r.clone(), a, &[]));
    probe!("back", back(&t, r.clone()));
    probe!("dismiss_group", dismiss_group(&t, r.clone(), 1));
    probe!("dismiss", dismiss(&t, r.clone(), &[], w));
    probe!("validate_restored", validate_restored(&t, &r));
    probe!("stack", stack(&r));
    probe!("top", top(&r));
    probe!("depth", depth(&r));
    probe!("params", params(&r, "id"));
    probe!("ViewportGeometry.default", ViewportGeometry::default());
    probe!(
        "ViewportGeometry.with_hinge",
        ViewportGeometry::with_hinge(800, true, 400, 1)
    );
    probe!(
        "ViewportGeometry.with_separating_hinge",
        ViewportGeometry::with_separating_hinge(800, true, true, 400, 0)
    );
    probe!("ViewportGeometry.width_class", g.width_class());
    probe!(
        "ViewportGeometry.from_width_class",
        ViewportGeometry::from_width_class(w)
    );
    probe!("SplitSpec.is_open", s.is_open(g));
    probe!(
        "compute_column_rects",
        compute_column_rects(0, 800, &[Some(40)], g, false)
    );
    probe!("project_stacks", project_stacks(&t, &r, &[]));
    probe!(
        "project_stacks_for_width",
        project_stacks_for_width(&t, &r, &[], w)
    );
    probe!(
        "project_stacks_for_viewport",
        project_stacks_for_viewport(&t, &r, &[], &[], g)
    );
    probe!(
        "active_split_layout",
        active_split_layout(&r, &rows, &[], g, 0, 800, false, false)
    );
    std::fs::write(std::env::var("ROUTE_TRANSCRIPT").unwrap(), log).unwrap();
}

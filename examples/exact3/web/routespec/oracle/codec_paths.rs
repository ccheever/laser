#[test]
fn routespec_codec_paths() {
    use routespec_ffi::exercise;
    let raw = contract::compile(GUARD_SOURCE).unwrap();
    let plan = Plan::new(&raw);
    let s = rich_codec_spec();
    let stock = original_codec::rich_codec_spec();
    let expected = original_codec::CodecSpec::from_plan(&plan);
    let actual = exercise("from_plan", "web_route_codec_read", || {
        CodecSpec::from_plan(&plan)
    });
    assert_eq!(format!("{actual:?}"), format!("{expected:?}"));
    assert_eq!(
        exercise("param_names", "web_routespec_names", || s.param_names()),
        stock.param_names()
    );
    assert_eq!(
        exercise("all_query_names", "web_routespec_names", || s
            .all_query_names()),
        stock.all_query_names()
    );
    assert_eq!(
        exercise("scoped", "web_routespec_features", || s
            .has_route_scoped_queries()),
        stock.has_route_scoped_queries()
    );
    assert_eq!(
        exercise("typed", "web_routespec_features", || s.has_typed_params()),
        stock.has_typed_params()
    );
    assert_eq!(
        exercise("needs_encoder", "web_routespec_features", || s
            .needs_encoder()),
        stock.needs_encoder()
    );
    assert_eq!(
        exercise("plan_needs_encoder", "web_routespec_features", || {
            plan_needs_encoder(&plan)
        }),
        original_codec::plan_needs_encoder(&plan)
    );
    assert_eq!(
        exercise("emit_js", "web_routespec_guard_expr", || s.guards[0]
            .allow
            .emit_js()),
        stock.guards[0].allow.emit_js()
    );
    assert_eq!(
        exercise("split_parts", "web_routespec_split", || split_parts(
            "/a/:b", false
        )),
        original_codec::split_parts("/a/:b", false)
    );
    assert_eq!(
        exercise("emit_codec", "web_route_codec_emit", || emit_codec(&s)),
        original_codec::emit_codec(&stock)
    );
    for name in ["web_route_codec_read", "web_route_codec_emit"] {
        assert_eq!(
            exercise("emit_for_plan", name, || emit_for_plan(&plan)),
            original_codec::emit_for_plan(&plan)
        );
    }
    for name in ["web_routespec_guard_failure", "web_routespec_guards"] {
        assert_eq!(
            exercise("emit_guards", name, || emit_guards(&plan, &[0])),
            original_codec::emit_guards(&plan, &[0])
        );
    }
}

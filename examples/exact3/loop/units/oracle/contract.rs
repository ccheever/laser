#[test]
fn lo_contract() {
    budget::lo_budget_contract();
    budget::lo_rank_contract();
    lo_graph_contract();
    lo_lookup_contract();
    budget::lo_wide_contract();
    budget::lo_index_contract();
    budget::lo_events_contract();
    lo_settings_contract();
    budget::lo_projection_contract();
    lo_limits_contract();
    lo_definition_contract();
    lo_selection_contract();
    lo_declared_contract();
    lo_decode_contract();
    lo_time_contract();
    game_scope::lo_workspace_contract();
    budget::lo_warning_contract();
    budget::lo_copy_contract();
    budget::lo_report_contract();
    lo_load_contract();
    budget::lo_margin_contract();
    game_scope::lo_scope_contract();
    game_scope::lo_membership_contract();
    blocking_policy::lo_command_contract();
    blocking_policy::lo_review_contract();
    blocking_policy::lo_route_contract();
    blocking_policy::lo_covered_contract();
    blocking_policy::lo_chain_contract();
    lo_trigger_contract();
    lo_product_contract();
    blocking_policy::lo_flag_contract();
    lo_requirements_contract();
    let u = Unit {
        gate: Some(true),
        measured_ms: Some(9),
        ..Unit::default()
    };
    assert!(u.gate());
    assert_eq!(u.hourly_host(), Platform::Macos);
    assert_eq!(u.price(), 9);
    assert!(u.hard_over(6000, 0));
    assert_eq!(file_unit("loop/tables/units/r.toml"), Some("r"));
    assert!(control("scripts/hourly"));
    assert!(game_scope::game_path("game/sub"));
    assert!(blocking_policy::literal("test"));
    assert!(blocking_policy::lo_prepare("test -f file"));
}

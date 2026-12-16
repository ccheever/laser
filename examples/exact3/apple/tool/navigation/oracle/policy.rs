// Appended after the unmodified private owner_policy, only in scratch.
#[test]
fn navigation_policy_vectors() {
    use exact_schema::{PropId as P, StyleId as S};
    use serde_json::json;
    use std::io::Write;
    let ids = [
        P::InteractiveWidget as u16,
        P::NavigationBack as u16,
        P::NavigationBar as u16,
        P::NavigationScroll as u16,
        P::ReorderFor as u16,
        P::SearchResultsPlacement as u16,
        S::SafeArea as u16,
        S::PaddingTop as u16,
        S::PaddingBottom as u16,
        S::PaddingLeft as u16,
        S::PaddingRight as u16,
        exact_plan::EventKind::Scrollend as u16,
    ];
    let mut file = std::fs::File::create(std::env::var("NAV_POLICY").unwrap()).unwrap();
    let mut paths = vec![
        "apps/apple-navigation/app.contract".to_owned(),
        "apps/apple-tabs/app.contract".to_owned(),
        "apple/tool/tests/alerts/held_press.contract".to_owned(),
    ];
    for name in [
        "auto_tab_roots",
        "empty_first_scroll",
        "heading",
        "inset_work",
        "late_scroll",
        "painted_back_transition",
        "painted_backing",
        "painted_focus",
        "painted_margins",
        "painted_scroll",
        "painted_sheet",
        "painted_tabs",
        "painted_toggle",
        "retained_scroll",
        "route_free_viewport",
        "stationary_siblings",
        "tabbed",
        "visit_dialog",
        "window_padding",
    ] {
        paths.push(format!("apple/tool/tests/navigation/{name}.contract"));
    }
    for name in [
        "plain",
        "paint",
        "cover",
        "both",
        "inner",
        "inner-cover",
        "golden",
        "law-2-1",
        "law-8-1",
        "law-2-8",
        "law-8-8",
        "viewport-work--false",
        "viewport-work--true",
        "viewport-work-auto-false",
        "viewport-work-auto-true",
        "viewport-work-cover-false",
        "viewport-work-cover-true",
    ] {
        paths.push(format!("target/navigation-phase/{name}/app.contract"));
    }
    let hex = |s: &[u8]| s.iter().map(|v| format!("{v:02x}")).collect::<String>();
    for path in paths {
        let plan = contract::compile_path(&crate::root().join(&path))
            .unwrap_or_else(|err| panic!("{path} {err:?}"));
        let p = owner_policy(&plan);
        let v = navigation_views::project(&plan);
        let inputs = [
            plan.router.is_some(),
            !plan.route_inspectors.is_empty(),
            crate::selection::header_search(&plan),
            exact_core_link::plan_uses_element_scroll(&plan),
        ];
        let flags = [
            p.enabled,
            p.keep_height,
            p.owner_keyboard,
            p.regions,
            p.inspector,
            p.search_detail,
            p.inset_padding,
            p.dynamic_inset_padding,
            p.scroll_credit,
            p.reorder_credit,
            p.element_scroll,
            p.scroll_indicators,
            p.scroll_completion,
            p.routed,
        ];
        let tables = navigation_core::Tables::new(&plan);
        let buffer: Vec<_> = tables.p.iter().flat_map(|n| n.to_le_bytes()).collect();
        let row = json!([
            path,
            ids,
            hex(&v.nodes),
            hex(&v.bindings),
            hex(&v.events),
            v.derives,
            hex(&plan.code),
            hex(&v.spans),
            hex(&v.text),
            inputs,
            flags,
            hex(&buffer),
            hex(&tables.text),
            exact_core_plan::dialog_commands_required(&plan),
            plan.routes.iter().map(|r| r.tab).collect::<Vec<_>>(),
            plan.routes.iter().filter(|r| r.tab).count()
        ]);
        writeln!(file, "{row}").unwrap();
    }
}

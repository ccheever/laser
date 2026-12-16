use exact_plan::{builder::PlanBuilder, Code, TypeKind};
pub fn fixture() -> PlanBuilder {
    fixture_first(true)
}

// With a non-tab first route and two tabs after it, the first live row
// carries tab contexts. Rust's not-found fallback must not inherit them.
pub fn fixture_first(first_tab: bool) -> PlanBuilder {
    let mut b = PlanBuilder::default();
    let s = b.primitive(TypeKind::String);
    let n = b.primitive(TypeKind::Number);
    let params = b.record("Params", &[("id", s)]);
    let entry = b.record(
        "Entry",
        &[
            ("id", n),
            ("name", s),
            ("url", s),
            ("tab", s),
            ("params", params),
            ("fragment", s),
        ],
    );
    let stack = b.list(entry);
    let tab = b.record("Tab", &[("name", s), ("stack", stack)]);
    let tabs = b.list(tab);
    let router = b.record("Router", &[("tab", s), ("tabs", tabs), ("next", n)]);
    let id = b.slot("nav", router, Code::default());
    b.set_router(id);
    let first = b.route("home", "/", None, first_tab, false);
    b.route("item", "/item/:id", Some(first), false, false);
    b.route("products", "/products", Some(first), false, false);
    b.query_param("category");
    b
}

pub fn invalid_tables() -> Vec<(&'static str, PlanBuilder)> {
    use exact_plan::{RoutesId, Value};
    let mut orphan = fixture();
    orphan.route("orphan", "/orphan", Some(RoutesId(9)), false, false);
    let mut max_parent = fixture();
    max_parent.route("orphan", "/orphan", Some(RoutesId(u32::MAX)), false, false);
    let mut cases = vec![("orphan", orphan), ("max_parent", max_parent)];
    let mut tab_contexts = fixture_first(false);
    tab_contexts.route("left", "/left", None, true, false);
    tab_contexts.route("right", "/right", None, true, false);
    tab_contexts.route("lost", "/lost", None, false, true);
    cases.push(("tab_contexts", tab_contexts));
    let mut order = fixture();
    order.route(
        "other",
        "/r20_0/:id",
        Some(RoutesId(u32::MAX)),
        false,
        false,
    );
    let nf = order.route("r20_1", "/products", Some(RoutesId(u32::MAX)), false, true);
    order.set_route_pages(nf, "@static", &[Value::str("é")]);
    cases.push(("parent_order", order));
    let mut invalid_status = fixture();
    invalid_status.redirect("/old/:x", RoutesId(1), "id=x", 99);
    cases.push(("bad_status", invalid_status));
    let mut past_end = fixture();
    past_end.redirect("/old/:x", RoutesId(3), "id=x", 301);
    cases.push(("past_end", past_end));
    for (label, name, pattern, conflict, pages) in [
        ("shadow", "home", "", false, true),
        ("pattern", "home", "/p/:id", false, true),
        ("products", "products", "", false, true),
        ("unrelated", "other", "", false, true),
        ("no_pages", "home", "", false, false),
        ("capture", "item", "", false, true),
        ("precedence", "home", "", true, true),
        ("control", "home", "", true, false),
    ] {
        let mut b = fixture();
        let parent = if conflict {
            b.route("edit", "/products", Some(RoutesId(2)), false, false)
        } else {
            RoutesId(2)
        };
        let nf = b.route(name, pattern, Some(parent), false, true);
        if pages {
            b.set_route_pages(nf, "@static", &[Value::str("1")]);
        }
        cases.push((label, b));
    }
    cases
}

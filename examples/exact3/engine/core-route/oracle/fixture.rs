use exact_plan::{builder::PlanBuilder, Code, TypeKind};
pub fn fixture() -> PlanBuilder {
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
    let first = b.route("home", "/", None, true, false);
    b.route("item", "/item/:id", Some(first), false, false);
    b.route("products", "/products", Some(first), false, false);
    b.query_param("category");
    b
}

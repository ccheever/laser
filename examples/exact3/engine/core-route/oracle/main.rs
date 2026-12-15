#[path = "adapter/wire.rs"]
mod wire;
use exact_core_route::{canonical_url, web_entry_url};
use exact_plan::{builder::PlanBuilder, Code, TypeKind};
fn hex(b: &[u8]) -> String {
    b.iter().map(|v| format!("{v:02x}")).collect()
}
fn main() {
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
    let first = b.route("home", "/", None, false, false);
    b.route("item", "/item/:id", Some(first), false, false);
    b.route("products", "/products", Some(first), false, false);
    b.query_param("category");
    let p = b.plan();
    let wire = wire::Wire::plan(p);
    println!(
        "plan {}",
        hex(&wire
            .0
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect::<Vec<_>>())
    );
    let mut cases = [
        "/",
        "/item/%31",
        "/item/%ff",
        "/item/%2f",
        "/missing",
        "/products?category=storage",
        "/products?campaign=tag",
        "/products?category=a%2bb",
        "/products?%ZZ=1",
        "/products?category=1&category=2",
        "/products?ref#section",
        "/products?_campaign=tag",
        "/products?category",
        "/products?category=%ZZ",
        "/products?%63ampaign=tag&category=x",
    ]
    .map(String::from)
    .to_vec();
    let mut seed = 41u32;
    for _ in 0..10 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(format!("/item/%{:02x}", seed >> 24))
    }
    for s in cases {
        for op in [0, 1] {
            let r = if op == 0 {
                canonical_url(p, Some(&s))
            } else {
                web_entry_url(p, &s)
            };
            let (code, v, fix) = match r {
                Ok(v) => (0, v, ""),
                Err(e) => (e.reason as u32 + 1, e.detail, e.fix),
            };
            println!(
                "url {op} {} {code} {} {}",
                hex(s.as_bytes()),
                hex(v.as_bytes()),
                hex(fix.as_bytes())
            );
        }
    }
}

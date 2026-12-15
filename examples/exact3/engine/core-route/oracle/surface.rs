// Link the untouched crate and an independent ABI-facing module in one process.
#[allow(dead_code, unused_imports)]
#[path = "adapter/lib.rs"]
mod candidate;
mod fixture;
use exact_core_route as stock;
use exact_plan::{RouteParamKind, RoutePresentation, RoutesId, Value};
fn main() {
    let mut b = fixture::fixture();
    let item = RoutesId(1);
    let products = RoutesId(2);
    b.route_window(item, 1);
    b.route_window(products, 2);
    b.route_split(RoutesId(0), 330, 680);
    b.set_route_presentation(item, RoutePresentation::Sheet, "medium,large");
    b.route_param(
        products,
        "category",
        true,
        RouteParamKind::Text,
        true,
        false,
        "",
        "",
    );
    b.redirect("/before/:id", item, "id=id", 302);
    let p = b.plan();
    let r = stock::Routes::new(p).unwrap();
    let k = candidate::Routes::new(p).unwrap();
    assert_eq!(r.presentations(), k.presentations());
    assert_eq!(r.splits(), k.splits());
    assert_eq!(r.window_policies(), k.window_policies());
    assert_eq!(r.identity_queries(), k.identity_queries());
    for i in 0..5 {
        assert_eq!(r.detents(i), k.detents(i))
    }
    assert_eq!(
        stock::check_open_patterns(p),
        candidate::check_open_patterns(p)
    );
    let mut cases = 0;
    for raw in [
        "/",
        "/item/42",
        "/item/%31#fragment",
        "/products?category=storage",
        "/before/42",
        "/before/%2f",
        "/missing",
    ] {
        assert_eq!(r.canonical_url(raw), k.canonical_url(raw), "{raw}");
        assert_eq!(r.resolve_redirect(raw), k.resolve_redirect(raw), "{raw}");
        for origin in [None, Some("https://example.org"), Some("invalid")] {
            for policy in [None, Some(false), Some(true)] {
                assert_eq!(
                    r.entity_key(raw, policy, origin),
                    k.entity_key(raw, policy, origin),
                    "{raw} {origin:?} {policy:?}"
                );
                cases += 1;
            }
        }
        for rooted in [false, true] {
            let launch = if rooted {
                r.launch_rooted(raw)
            } else {
                r.launch(raw)
            };
            let result = if rooted {
                k.launch_rooted(raw)
            } else {
                k.launch(raw)
            };
            assert_eq!(launch, result, "{raw}");
            if let Ok(value) = launch {
                assert_eq!(r.router(&value), k.router(&value));
                assert_eq!(r.tab_return(&value), k.tab_return(&value));
                assert_eq!(r.back_top_visit(&value), k.back_top_visit(&value));
                for root in [None, Some(0), Some(1), Some(u64::MAX)] {
                    assert_eq!(
                        r.back_popped_visits(&value, root),
                        k.back_popped_visits(&value, root)
                    )
                }
            }
        }
    }
    let v = r.launch("/item/1").unwrap();
    let other = r.launch("/").unwrap();
    let nested = k.spelled(&v, |_| {
        k.router(&other);
        None
    });
    assert_eq!(nested, Some(None));
    assert_eq!(
        k.spelled(&v, |_| Some("fresh".into())),
        Some(Some("fresh".into()))
    );
    for bad in [
        Value::Unit,
        Value::record(vec![]),
        Value::record(vec![
            Value::str("home"),
            Value::list(vec![]),
            Value::Number(1.),
        ]),
    ] {
        assert_eq!(r.router(&bad), k.router(&bad));
        assert_eq!(r.entry(&bad), k.entry(&bad));
        assert_eq!(r.back_top_visit(&bad), k.back_top_visit(&bad));
    }
    let (mut r, mut k) = (r, k);
    for table in [&mut r.table, &mut k.table] {
        table.routes[item.0 as usize].pattern = "/renamed/:id".into();
    }
    for raw in ["/renamed/42", "/item/42", "/before/42"] {
        assert_eq!(r.canonical_url(raw), k.canonical_url(raw));
        assert_eq!(r.launch(raw), k.launch(raw));
        assert_eq!(r.resolve_redirect(raw), k.resolve_redirect(raw));
    }
    assert_eq!(r.router(&v), k.router(&v));
    r.table.routes.pop();
    k.table.routes.pop();
    assert_eq!(r.launch("/products"), k.launch("/products"));
    for table in [&mut r.table, &mut k.table] {
        table.routes[0].pattern = "invalid".into();
    }
    assert_eq!(
        r.resolve_redirect("/before/42"),
        k.resolve_redirect("/before/42")
    );
    println!("{cases}");
}

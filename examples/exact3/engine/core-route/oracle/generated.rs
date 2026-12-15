include!("pairs.rs");
#[path = "adapter/bindings.rs"]
#[allow(dead_code, unused_imports)]
mod classifier;
mod fixture;
use exact_core_route as stock;
use exact_plan::RoutesId;

fn edges(pairs: &mut Pairs) {
    for (from, to, mapping, swap) in [
        ("/old/:x", RoutesId(99), "id=x", false),
        ("/legacy/:old", RoutesId(2), "id=old", true),
        ("/legacy/:old", RoutesId(2), "ignored,id=old", false),
    ] {
        let mut b = fixture::fixture();
        b.route("second", "/second", None, true, false);
        b.query_param("cat");
        b.redirect(from, to, mapping, 301);
        let mut p = b.plan().clone();
        p.routes.swap(1, 3);
        p.routes.swap(2, 3);
        let mut r = stock::Routes::new(&p).unwrap();
        let mut k = candidate::Routes::new(&p).unwrap();
        if swap {
            r.table.routes.swap(2, 3);
            k.table.routes.swap(2, 3);
        }
        for raw in [
            "/item/%37",
            "/products?cat=%61",
            "/legacy/42",
            "/item//7",
            "/products/",
        ] {
            pairs.pair(
                "audit_redirect",
                (from, raw),
                r.resolve_redirect(raw),
                || k.resolve_redirect(raw),
            );
            pairs.pair("audit_canonical", (from, raw), r.canonical_url(raw), || {
                k.canonical_url(raw)
            });
        }
    }
}

fn main() {
    let mut pairs = Pairs::default();
    for (label, b) in fixture::invalid_tables() {
        let p = b.plan();
        pairs.pair(
            "invalid_validate",
            label,
            stock::canonical_url(p, None),
            || candidate::canonical_url(p, None),
        );
        for raw in ["/products", "/item/7", "/item/1", "/item/2"] {
            pairs.pair(
                "invalid_url",
                (label, raw),
                stock::canonical_url(p, Some(raw)),
                || candidate::canonical_url(p, Some(raw)),
            );
            pairs.pair(
                "invalid_web",
                (label, raw),
                stock::web_entry_url(p, raw),
                || candidate::web_entry_url(p, raw),
            );
        }
    }
    edges(&mut pairs);
    tables(&mut pairs);
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        pairs.pair("whitespace", c, c.is_whitespace(), || {
            classifier::cr_space(c.encode_utf8(&mut [0; 4]).as_bytes()).unwrap()
        });
    }
    let mut b = fixture::fixture();
    b.redirect("/before/:id", RoutesId(1), "id=id", 302);
    let p = b.plan();
    pairs.pair("patterns", (), stock::check_open_patterns(p), || {
        candidate::check_open_patterns(p)
    });
    pairs.pair("new", (), stock::Routes::new(p).map(drop), || {
        candidate::Routes::new(p).map(drop)
    });
    let r = stock::Routes::new(p).unwrap();
    let k = candidate::Routes::new(p).unwrap();
    let v = r.launch("/item/1").unwrap();
    let router = r.router(&v).unwrap();
    pairs.pair("value", (), r.value(&router), || k.value(&router));
    pairs.pair("router", (), r.router(&v), || k.router(&v));
    pairs.pair("spelled", (), r.spelled(&v, |_| Some("x".into())), || {
        k.spelled(&v, |_| Some("x".into()))
    });
    pairs.pair("tab_return", (), r.tab_return(&v), || k.tab_return(&v));
    pairs.pair("back_top", (), r.back_top_visit(&v), || {
        k.back_top_visit(&v)
    });
    pairs.pair("popped", (), r.back_popped_visits(&v, None), || {
        k.back_popped_visits(&v, None)
    });
    pairs.pair("selected", (), r.selected(&v, || {}).is_some(), || {
        k.selected(&v, || {}).is_some()
    });
    let ra = r.selected(&v, || {}).unwrap();
    let ka = k.selected(&v, || {}).unwrap();
    for i in [0, 1, 2, 3, u32::MAX] {
        pairs.pair("over", i, ra.over(i).map(Vec::from_iter), || {
            ka.over(i).map(Vec::from_iter)
        });
    }
    let e = router.tabs[0].stack.last().unwrap();
    let ev = r.entry_value(e);
    pairs.pair("entry_value", (), ev.clone(), || k.entry_value(e));
    pairs.pair("entry", (), r.entry(&ev), || k.entry(&ev));
    let mut g = Seed(0x902d);
    for i in 0..1_000_000 {
        let prefix = g.one(&[
            "/item/",
            "/before/",
            "/products",
            "/",
            "//",
            "/item/",
            "/missing/",
            "https://a.test/item/",
        ]);
        let atom = g.one(&[
            "", "%", "%37", "%2f", "%00", "%c3%28", "..", ".", "é", "\n", "🦀", "a b", "%20", "/",
            "%ff", "%3F", "%23",
        ]);
        let part = if i < 256 {
            format!("%{i:02x}")
        } else if i < 260 {
            "x".repeat(5999 + i - 256)
        } else {
            format!("{atom}{}", g.pick(1_000_000))
        };
        let query = g.one(&[
            "",
            "?category=",
            "?x=",
            "?_x=1&category=",
            "?category=1&category=",
            "?",
            "?category=a+b&x=",
        ]);
        let frag = g.one(&["", "#", "#frag", "#a%20b", "#%", "#λ", "#\t"]);
        let raw = if i % 17 == 0 {
            format!("/products?category={part}{frag}")
        } else {
            format!("{prefix}{part}{query}{atom}{frag}")
        };
        let s = raw.as_str();
        let input = if i % 257 == 0 { None } else { Some(s) };
        let origin = g.one(&[
            None,
            Some("https://EXAMPLE.test"),
            Some("\u{2003}https://a.test\u{a0}"),
            Some("bad\n"),
        ]);
        let reuse = g.one(&[None, Some(true), Some(false)]);
        pairs.pair("canonical", input, stock::canonical_url(p, input), || {
            candidate::canonical_url(p, input)
        });
        pairs.pair("web", s, stock::web_entry_url(p, s), || {
            candidate::web_entry_url(p, s)
        });
        pairs.pair("routes", s, r.canonical_url(s), || k.canonical_url(s));
        pairs.pair("redirect", s, r.resolve_redirect(s), || {
            k.resolve_redirect(s)
        });
        pairs.pair(
            "entity",
            (s, reuse, origin),
            r.entity_key(s, reuse, origin),
            || k.entity_key(s, reuse, origin),
        );
        pairs.pair("launch", s, r.launch(s), || k.launch(s));
        pairs.pair("rooted", s, r.launch_rooted(s), || k.launch_rooted(s));
        pairs.pair(
            "from_launch",
            s,
            stock::Routes::from_launch(p, s)
                .map(|(r, v)| (r.launch_refusal().map(str::to_owned), v)),
            || {
                candidate::Routes::from_launch(p, s)
                    .map(|(r, v)| (r.launch_refusal().map(str::to_owned), v))
            },
        );
        pairs.pair(
            "from_rooted",
            s,
            stock::Routes::from_launch_rooted(p, s)
                .map(|(r, v)| (r.launch_refusal().map(str::to_owned), v)),
            || {
                candidate::Routes::from_launch_rooted(p, s)
                    .map(|(r, v)| (r.launch_refusal().map(str::to_owned), v))
            },
        );
    }
    pairs.report();
}
// Vary declarations independently of the URL stream. Keep the seed and
// round in failure messages so even a refusal-order mismatch is reproducible.
fn tables(pairs: &mut Pairs) {
    use exact_plan::{RouteParamKind::*, Value};
    let mut g = Seed(0xdab_1e5);
    let mut rejected = 0;
    for i in 0..1_000_000 {
        let mut b = fixture::fixture();
        let extra = 1 + g.pick(4);
        for j in 0..extra {
            let name = format!("r{i}_{j}");
            let path = format!("/{name}/:id");
            let id = b.route(
                g.one(&[&name[..], &name, "home", "item", "products", "other"]),
                g.one(&[
                    &path[..],
                    &path,
                    "",
                    "//",
                    "/products",
                    "/edit/:x/:x",
                    "/é",
                    "/p/:id",
                    "/x/",
                ]),
                g.one(&[
                    None,
                    Some(RoutesId(0)),
                    Some(RoutesId(1)),
                    Some(RoutesId(2)),
                    Some(RoutesId(9)),
                    Some(RoutesId(u32::MAX)),
                ]),
                g.pick(5) == 0,
                g.pick(3) == 0,
            );
            if g.pick(2) == 0 {
                b.set_route_pages(id, "@static", &[Value::str(g.one(&["1", "2", "é", ""]))]);
            }
        }
        if g.pick(3) == 0 {
            b.set_route_pages(RoutesId(1), "@static", &[Value::str("7")]);
        }
        if g.pick(3) == 0 {
            b.query_param(g.one(&["category", "id", "x"]));
        }
        for _ in 0..g.pick(4) {
            b.route_param(
                RoutesId(g.pick(8) as u32),
                g.one(&["category", "id", "x"]),
                g.pick(2) == 0,
                g.one(&[Text, SafeUint, SafeInt, Bool, Enum]),
                g.pick(2) == 0,
                g.pick(2) == 0,
                g.one(&["", "1", "true", "é"]),
                g.one(&["", "1,2", "red,blue"]),
            );
        }
        for _ in 0..g.pick(3) {
            b.redirect(
                g.one(&["/old/:x", "/products", "//", "/item/:id"]),
                g.one(&[RoutesId(1), RoutesId(2), RoutesId(99)]),
                g.one(&["", "id=x", "id=id", "bad,id=x", "x="]),
                g.one(&[301, 302, 99, 65837]),
            );
        }
        for _ in 0..g.pick(6) {
            b.route_window(RoutesId(g.pick(8) as u32), g.pick(4) as u32);
        }
        if g.pick(2) == 0 {
            b.route_split(RoutesId(g.pick(8) as u32), 330, 680);
        }
        let p = b.plan();
        let raw = g.one(&[
            "/products",
            "/item/1",
            "/item/7",
            "/item/%ff",
            "/item/9007199254740993",
            "/old/2",
            "/p/2#x",
            "/é",
            "//",
            "/../",
            "/products?category=red",
        ]);
        let reference = stock::canonical_url(p, None);
        rejected += usize::from(reference.is_err());
        pairs.pair("table_validate", (i, p), reference, || {
            candidate::canonical_url(p, None)
        });
        pairs.pair(
            "table_url",
            (i, raw, p),
            stock::canonical_url(p, Some(raw)),
            || candidate::canonical_url(p, Some(raw)),
        );
        pairs.pair(
            "table_web",
            (i, raw, p),
            stock::web_entry_url(p, raw),
            || candidate::web_entry_url(p, raw),
        );
        pairs.pair(
            "table_patterns",
            (i, p),
            stock::check_open_patterns(p),
            || candidate::check_open_patterns(p),
        );
        macro_rules! metadata {
            ($r:ident) => {
                $r::Routes::new(p).map(|r| {
                    (
                        r.presentations().to_vec(),
                        r.splits().to_vec(),
                        r.window_policies().to_vec(),
                        r.identity_queries().to_vec(),
                        (0..p.routes.len())
                            .map(|idx| r.detents(idx).to_owned())
                            .collect::<Vec<_>>(),
                    )
                })
            };
        }
        pairs.pair("table_new", (i, p), metadata!(stock), || {
            metadata!(candidate)
        });
    }
    assert!(rejected > 0 && rejected < 1_000_000);
    eprintln!("table validation refusals {rejected}");
}

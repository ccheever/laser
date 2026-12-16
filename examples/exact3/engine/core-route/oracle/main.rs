#[path = "adapter/wire.rs"]
mod wire;
use exact_core_route::{canonical_url, web_entry_url};
mod fixture;
fn hex(b: &[u8]) -> String {
    b.iter().map(|v| format!("{v:02x}")).collect()
}
fn main() {
    assert_eq!(wire::width(u32::MAX as usize), Ok(u32::MAX));
    assert_eq!(wire::width(u32::MAX as usize + 1), Err(wire::LIMIT));
    let b = fixture::fixture();
    let p = b.plan();
    let wire = wire::Wire::plan(p).unwrap();
    println!(
        "plan {}",
        hex(&wire
            .0
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect::<Vec<_>>())
    );
    navigation(p);
    audit_redirects();
    invalid_tables();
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
fn pack(v: &exact_plan::Value, out: &mut Vec<u8>) {
    use exact_plan::Value;
    match v {
        Value::Number(n) => {
            out.push(4);
            out.extend((*n as u64).to_le_bytes())
        }
        Value::Record(xs) | Value::List(xs) => {
            out.push(if matches!(v, Value::Record(_)) { 3 } else { 2 });
            out.extend((xs.len() as u32).to_le_bytes());
            for x in xs.iter() {
                pack(x, out)
            }
        }
        _ => {
            let s = v.as_str().unwrap();
            out.push(1);
            out.extend((s.len() as u32).to_le_bytes());
            out.extend(s.as_bytes())
        }
    }
}
fn navigation(p: &exact_plan::Plan) {
    use exact_core_route::Routes;
    for raw in [
        "/",
        "/item/7#section",
        "/products?category=storage",
        "/unknown",
    ] {
        for rooted in [false, true] {
            let (r, v) = if rooted {
                Routes::from_launch_rooted(p, raw)
            } else {
                Routes::from_launch(p, raw)
            }
            .unwrap();
            let mut bytes = Vec::new();
            pack(&v, &mut bytes);
            let reads = std::cell::Cell::new(0);
            let selected = r.selected(&v, || reads.set(reads.get() + 1)).unwrap();
            let over: Vec<_> = selected.over(0).unwrap().collect();
            let pop = r.back_popped_visits(&v, None);
            let mut x = Vec::new();
            for ids in [over, pop] {
                x.extend((ids.len() as u32).to_le_bytes());
                for id in ids {
                    x.extend(id.to_le_bytes())
                }
            }
            println!(
                "nav {} {} {} {} {} {} {}",
                rooted as u32,
                hex(raw.as_bytes()),
                hex(r.launch_refusal().unwrap_or("").as_bytes()),
                hex(&bytes),
                r.router(&v).is_some() as u32,
                reads.get(),
                hex(&x)
            )
        }
    }
    let r = Routes::new(p).unwrap();
    let input = r.launch("/").unwrap();
    let mut calls = 0;
    for _ in 0..2 {
        r.spelled(&input, |_| {
            calls += 1;
            Some("/".into())
        })
        .unwrap();
    }
    println!("cache {calls}");
    for n in [
        0.,
        -0.,
        0.5,
        1.,
        -1.,
        42.,
        9007199254740991.,
        9007199254740992.,
        f64::INFINITY,
        f64::NAN,
    ] {
        let router = r.router(&input).unwrap();
        let e = exact_core_route::top(&router).unwrap();
        let exact_plan::Value::Record(fields) = r.entry_value(e) else {
            unreachable!()
        };
        let mut fields = fields.to_vec();
        fields[0] = exact_plan::Value::Number(n);
        let value = exact_plan::Value::record(fields);
        let id = r.entry(&value).map_or(9007199254740992, |e| e.id);
        println!("integer {} {id}", n.to_bits())
    }
}

// Capture both the immutable declaration and the public table seen on a call.
fn audit_redirects() {
    use exact_core_route::Routes;
    use exact_plan::RoutesId;
    for (from, target, mapping, swap) in [
        ("/old/:x", RoutesId(99), "id=x", false),
        ("/legacy/:old", RoutesId(2), "id=old", true),
        ("/legacy/:old", RoutesId(2), "ignored,id=old", false),
    ] {
        let mut b = fixture::fixture();
        b.route("second", "/second", None, true, false);
        b.query_param("cat");
        b.redirect(from, target, mapping, 301);
        let mut p = b.plan().clone();
        p.routes.swap(1, 3);
        p.routes.swap(2, 3);
        let mut r = Routes::new(&p).unwrap();
        if swap {
            r.table.routes.swap(2, 3);
        }
        let wire = wire::Wire::plan(&p).unwrap().current(&r.table).unwrap();
        let packed = hex(&wire
            .0
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>());
        for (op, raw) in [
            (7, "/item/%37"),
            (7, "/products?cat=%61"),
            (7, "/legacy/42"),
            (7, "/legacy/%ff"),
            (7, "/original"),
            (0, "/legacy/42"),
            (5, "/item/42"),
        ] {
            let answer = match op {
                7 => r.resolve_redirect(raw),
                5 => r.entity_key(raw, Some(true), None).unwrap().unwrap(),
                _ => match r.canonical_url(raw) {
                    Ok(v) => v,
                    Err(_) => continue,
                },
            };
            println!(
                "audit {packed} {op} {} {}",
                hex(raw.as_bytes()),
                hex(answer.as_bytes())
            );
        }
    }
}

fn invalid_tables() {
    let encode = |s: &str| {
        if s.is_empty() {
            ".".to_string()
        } else {
            hex(s.as_bytes())
        }
    };
    for (label, b) in fixture::invalid_tables() {
        let p = b.plan();
        let packed = wire::Wire::plan(p).unwrap();
        println!(
            "table {label} {}",
            hex(&packed
                .0
                .iter()
                .flat_map(|w| w.to_le_bytes())
                .collect::<Vec<_>>())
        );
        match exact_core_route::Routes::new(p) {
            Ok(_) => println!("table_new ."),
            Err(err) => println!("table_new {}", hex(err.as_bytes())),
        }
        for (mode, raw) in [
            (2, ""),
            (0, "/products"),
            (1, "/products"),
            (0, "/item/7"),
            (1, "/item/7"),
            (0, "/item/1"),
            (0, "/item/2"),
            (0, "/nowhere/7"),
            (1, "/nowhere/7"),
        ] {
            let result = match mode {
                2 => canonical_url(p, None),
                1 => web_entry_url(p, raw),
                _ => canonical_url(p, Some(raw)),
            };
            let (code, text, fix) = match result {
                Ok(s) => (0, s, ""),
                Err(e) => (e.reason as u32 + 1, e.detail, e.fix),
            };
            println!(
                "table_url {mode} {} {code} {} {}",
                encode(raw),
                encode(&text),
                encode(fix)
            );
        }
    }
}

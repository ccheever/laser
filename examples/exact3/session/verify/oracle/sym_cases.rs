use exact_plan::Value;
use exact_session_verify::symmetry as r;
use serde_json::json;
use std::fs;
mod k {
    include!("adapter/symmetry.rs");
}

fn compare(file: &contract_syntax::File, world: bool, collection: bool) -> r::SymmetryReport {
    let expected = r::analyze_file(file, world, collection);
    let actual = k::analyze_file(file, world, collection);
    assert_eq!(actual.entities, expected.entities);
    assert_eq!(actual.disabled_reasons, expected.disabled_reasons);
    assert_eq!(actual.eligible(), expected.eligible());
    expected
}

pub fn analysis() {
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/session/verify/tests/id_and_enum.rs"
    ));
    let mut n = 0;
    for entry in fs::read_dir(std::path::Path::new(env!("RUST_TREE")).join("apps")).unwrap() {
        let p = entry.unwrap().path().join("app.contract");
        if !p.exists() {
            continue;
        }
        if let Ok(f) = contract_syntax::parse(&fs::read_to_string(p).unwrap()) {
            compare(&f, true, false);
            n += 1;
        }
    }
    assert!(n > 0);
    eprintln!("symmetry corpus {n}");
    for (name, events) in [
        ("let with_parse_id =", json!([[3, "", "", 0, false, false]])),
        (
            "let with_literal_route =",
            json!([
                [1, "/items/:id", "", 0, false, false],
                [4, "push", "", 0, false, false],
                [5, "push", "/items/1", 1, true, false]
            ]),
        ),
        (
            "let url_escape_src =",
            json!([
                [1, "/items/:id", "", 0, false, false],
                [6, "url", "", 0, false, false]
            ]),
        ),
        ("let eligible_src =", json!([])),
    ] {
        let src = tests
            .split(name)
            .nth(1)
            .unwrap()
            .split("r#\"")
            .nth(1)
            .unwrap()
            .split("\"#")
            .next()
            .unwrap();
        let f = contract_syntax::parse(src).unwrap();
        for (w, c) in [(true, false), (false, false), (true, true), (false, true)] {
            let report = compare(&f, w, c);
            println!(
                "{}",
                json!([
                    w,
                    c,
                    events,
                    report.entities.len(),
                    report.eligible(),
                    report.disabled_reasons
                ])
            );
        }
    }
    let src="type Row = {\n  id: Id<Row>,\n}\ncomponent App:\n  derive label = formatId(parseId<Row>(\"x\"))\n  derive link = path(\"name\", 1, \"y\")\n  view:\n    text \"ok\"\n";
    let file = contract_syntax::parse(src).unwrap();
    let report = compare(&file, false, true);
    let ev = json!([
        [4, "formatId", "", 0, false, false],
        [3, "", "", 0, false, false],
        [4, "path", "", 0, false, false],
        [5, "path", "name", 0, true, false],
        [5, "path", "", 1, false, true],
        [5, "path", "y", 2, true, false]
    ]);
    println!(
        "{}",
        json!([
            false,
            true,
            ev,
            report.entities.len(),
            report.eligible(),
            report.disabled_reasons
        ])
    );
}

macro_rules! state {
    ($m:ident,$i:expr) => {{
        use $m::{OrbitState, OrbitValue as O};
        let i: usize = $i;
        let id = |entity: &str, s: &str| O::Id {
            entity: entity.into(),
            spelling: s.into(),
        };
        let (a, b) = match i {
            0 => ("alpha", "beta"),
            1 => ("omega", "gamma"),
            _ => ("alpha", "alpha"),
        };
        let mut state = OrbitState {
            slots: vec![O::Record(vec![
                O::Plain(Value::str("Picked")),
                id("Item", a),
                id("Item", b),
            ])],
            url_params: vec![("id".into(), id("Item", a))],
            requests: vec![("getItem".into(), vec![id("Item", b)])],
            world_events: vec![("delivered".into(), vec![id("Item", a)])],
        };
        if i == 3 {
            state = OrbitState {
                slots: vec![],
                url_params: vec![],
                requests: vec![],
                world_events: vec![],
            };
        }
        if i == 4 {
            state.slots.push(O::Option(None));
            state.slots.push(O::Option(Some(Box::new(id("β", "")))));
            state.slots.push(O::List(vec![
                id("Item", "1"),
                id("β", "α"),
                id("Item", "2"),
                id("β", "α"),
                id("γ", ""),
            ]));
            state.slots.push(O::Plain(Value::record(vec![
                Value::Unit,
                Value::Bool(false),
                Value::Bool(true),
                Value::Number(-0.0),
                Value::Number(f64::from_bits(0x7ff8000000000311)),
                Value::str("long string in heap storage"),
                Value::Option(None),
                Value::some(Value::list(vec![Value::Number(3.125)])),
            ])));
        }
        if i >= 5 {
            for j in 0..(i % 33) {
                let name = format!("entity{}", j % 3);
                state
                    .slots
                    .push(id(&name, &format!("{}", (i * 31 + j * 7) % 11)));
            }
        }
        state
    }};
}

pub fn orbit() {
    for i in 0..512 {
        let want = r::canonicalize_orbit(&state!(r, i));
        let state = state!(k, i);
        let got = k::canonicalize_orbit(&state);
        assert_eq!(want.bytes, got.bytes);
        assert_eq!(want.digest, got.digest);
        assert_eq!(want.stored_ids, got.stored_ids);
        assert_eq!(want.distinct_ids, got.distinct_ids);
        assert_eq!(want.receipt_scope(), got.receipt_scope());
        if i < 7 {
            let view = k::View::new(&state);
            println!(
                "{}",
                json!([
                    view.data,
                    view.rows,
                    want.bytes,
                    want.digest,
                    want.stored_ids,
                    want.distinct_ids,
                    want.receipt_scope()
                ])
            );
        }
    }
    eprintln!("orbit 512");
}
pub fn bench() {
    use std::{hint::black_box, time::Instant};
    let a = state!(r, 32);
    let b = state!(k, 32);
    let want = r::canonicalize_orbit(&a);
    let got = k::canonicalize_orbit(&b);
    let view = k::View::new(&b);
    assert_eq!(want.bytes, got.bytes);
    eprintln!(
        "orbit capacity_rust={} capacity_k={} raw_bytes={} row_bytes={} table_bytes={}",
        want.bytes.capacity(),
        got.bytes.capacity(),
        view.data.capacity(),
        view.rows.capacity() * 4,
        view.rows.len() / 3 * 4
    );
    let measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..512 {
            if laser {
                black_box(k::canonicalize_orbit(black_box(&b)));
            } else {
                black_box(r::canonicalize_orbit(black_box(&a)));
            }
        }
        start.elapsed().as_nanos()
    };
    black_box((measure(true), measure(false)));
    for i in 0..21 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("orbit {r} {k} {}", measure(false));
    }
}

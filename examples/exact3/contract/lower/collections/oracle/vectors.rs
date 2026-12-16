use contract_syntax::{File, Span};
use serde_json::{json, Value};
use std::collections::BTreeSet;

fn coords(s: Span) -> [u32; 5] {
    [s.source_id, s.line, s.col, s.end_col, 0]
}

fn port(file: &File) -> Value {
    let mut decls = vec![];
    let mut names = ["", ""];
    for (i, d) in file.collections().iter().take(2).enumerate() {
        decls.push(u32::from(d.served.is_some()));
        decls.extend(coords(d.span));
        names[i] = &d.name;
    }
    let mut words = vec![];
    let mut data = String::new();
    if let Err(e) = contract_lower::check_collection_port(file) {
        data.push_str(e.id);
        data.push_str(&e.message);
        words.extend([
            0,
            u32::try_from(e.id.len()).expect("projection exceeds u32"),
            u32::try_from(e.id.len()).expect("projection exceeds u32"),
            u32::try_from(data.len()).expect("projection exceeds u32"),
        ]);
        words.extend(coords(e.span));
    }
    json!(["port", decls, names[0], names[1], data, words])
}

fn main() {
    let mut inputs = BTreeSet::new();
    for row in std::fs::read_to_string("inputs").unwrap().lines() {
        let (_, s): (String, String) = serde_json::from_str(row).unwrap();
        inputs.insert(s);
    }
    let mut seed = 0xc077ec7u32;
    for i in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut s = "\n".repeat((seed % 31) as usize);
        s.push_str("type T = {\n  id: string,\n}\n");
        for j in 0..2 {
            let from = if i & (1 << j) == 0 {
                "origin"
            } else {
                "from products()"
            };
            s.push_str(&format!(
                "collection n{seed}x{j}: T key id {from}:\n  order (id)\n"
            ));
        }
        s.push_str("component App\n  view\n    text \"Hello\"\n");
        contract_syntax::parse(&s).unwrap();
        inputs.insert(s);
    }
    let mut rows = BTreeSet::new();
    for value in [
        0.0,
        -0.0,
        0.1,
        -3.25,
        33554432.0,
        -33554432.0,
        33554436.0,
        -33554436.0,
        f64::MAX,
        f64::MIN,
        f64::NAN,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::from(f32::from_bits(1)),
    ] {
        let expected = exact_kernel_style::style::calc::narrow(value).to_bits();
        rows.insert(json!(["dimension", value.to_bits(), expected]).to_string());
    }
    for source in inputs {
        if let Ok(file) = contract_syntax::parse(&source) {
            rows.insert(port(&file).to_string());
            describe(&file, &mut rows);
        }
    }
    for path in [
        "",
        "/",
        "/errors",
        "/errors/x",
        "/error",
        "/0",
        "/0a",
        "/02/x",
        "/data/items",
        "/é",
        "x",
    ] {
        rows.insert(
            json!([
                "graphql",
                path,
                exact_plan::collection::served_graphql_pointer(path)
            ])
            .to_string(),
        );
    }
    boundaries(&mut rows);
    for names in [
        vec![],
        vec![""],
        vec!["id", "name", "id"],
        vec!["x", "y", "z", "x", "y", "x"],
        vec!["", "λ", "\0", "a", "aa", "λ"],
        vec!["a", "ab", "b", "bc", "c", "cd", "d", "de", "e", "ef"],
    ] {
        let mut pool = String::new();
        let mut ids = std::collections::HashMap::new();
        let mut ends = Vec::new();
        let mut output = Vec::new();
        for s in names {
            pool.push_str(s);
            ends.push(pool.len() as u32);
            let next = ids.len() as u32;
            output.push(*ids.entry(s).or_insert(next));
        }
        rows.insert(json!(["names", pool, ends, output]).to_string());
    }
    flow_vectors(&mut rows);
    for row in rows {
        println!("{row}");
    }
}

mod actions;

fn describe(file: &File, rows: &mut BTreeSet<String>) {
    use contract_lower::{lower_with_collection_port, LoweredPlan};
    let Ok(checked) = contract_types::check(file, contract_lower::tags::style) else {
        return;
    };
    let Ok(analysis) = contract_analyze::check(&checked) else {
        return;
    };
    let writes: Vec<_> = file
        .names
        .collection_writes()
        .map(|(s, w)| (*s, w.clone()))
        .collect();
    let (events, spans) = actions::project(&checked.expanded.root);
    let at = actions::spans(&spans);
    let words = actions::writes(file.names.collection_writes());
    match lower_with_collection_port(&checked, &analysis, None) {
        Err(errs) => {
            if let Some(e) = errs.iter().find(|e| e.id == "lower-collection-write-limit") {
                rows.insert(
                    json!(["actions", events, at, words, actions::spans(&[e.span]), []])
                        .to_string(),
                );
            }
        }
        Ok(LoweredPlan::Collection(plan, bytes)) => {
            work::filter(&plan, rows);
            let d = plan.declaration();
            let p = plan.plan();
            let shape = &checked.types.shapes.map[&file.collections()[0].shape];
            for (i, (id, (_, ty))) in p.type_(d.shape).fields.iter().zip(shape).enumerate() {
                let t = p.type_(p.field(id).ty);
                let served = d.served.is_some();
                let (kind, optional) =
                    exact_plan::collection::row_field(p, p.field(id).ty, served).unwrap();
                let expected = kind as u32
                    + 256 * u32::from(optional)
                    + 512 * u32::from(!d.entities[i].is_empty());
                rows.insert(
                    json!([
                        "held",
                        type_tag(ty),
                        served,
                        t.kind as u32,
                        t.elem.map_or(u32::MAX, |id| p.type_(id).kind as u32),
                        expected
                    ])
                    .to_string(),
                );
            }
            let slots: Vec<_> = p
                .slots
                .iter()
                .filter(|s| p.str(s.name).starts_with("#collection:"))
                .collect();
            let mut outcome = vec![];
            for (i, s) in slots.iter().enumerate() {
                let name = p.str(s.name);
                let subject = name.splitn(3, ':').last().unwrap();
                let init = p.code(s.init);
                rows.insert(json!(["slot", subject, i, name, init]).to_string());
                if i >= 3 && i % 2 == 1 {
                    outcome.push(
                        writes
                            .iter()
                            .position(|(_, w)| w.result.as_ref().is_some_and(|(n, _)| n == subject))
                            .unwrap(),
                    );
                }
            }
            rows.insert(json!(["actions", events, at, words, [], outcome]).to_string());
            rows.insert(
                json!([
                    "subject",
                    actions::spans(file.names.collection_reads()),
                    p.code(p.region(d.region).subject)
                ])
                .to_string(),
            );
            for site in d.sites.iter() {
                let code = p.code(p.action(site.action).body);
                let off = site.statement_offset as usize;
                let marker = &code[off..off + 2];
                let syntax = match site.operation {
                    exact_plan::collection::Operation::Add => 0,
                    exact_plan::collection::Operation::Put => 1,
                    exact_plan::collection::Operation::Remove => 3,
                    exact_plan::collection::Operation::Set => 2,
                };
                let input = [
                    site.action.0,
                    syntax,
                    site.statement_offset,
                    site.argument.offset,
                    site.argument.len,
                    site.pending.map_or(u32::MAX, |v| v.0),
                    site.result.map_or(u32::MAX, |v| v.0),
                    u32::from(marker[1] == 37),
                ];
                rows.insert(
                    json!(["write", input, [site.operation as u8, marker[0], marker[1]]])
                        .to_string(),
                );
                if let Some(numbers) = plan.set_fields(site) {
                    let fields = p.type_(d.shape).fields;
                    let key = d.key.0 - fields.start;
                    let mut args = vec![u32::MAX];
                    args.extend(numbers.iter().rev());
                    let mut want = vec![key];
                    want.extend(numbers);
                    rows.insert(json!(["set", fields.len, key, args, want]).to_string());
                }
            }
            for derive in p.derives.iter() {
                let name = p.str(derive.name);
                let (op, slots) = match name {
                    "opening" | "usable" | "unavailable" | "openFailure" => {
                        let op = match name {
                            "opening" => "pending",
                            "usable" => "current",
                            "unavailable" => "failed",
                            _ => "failure",
                        };
                        (op, vec![d.pending.0, d.current.0, d.failure.0])
                    }
                    "saving" | "saveFailed" | "saveFailure" => {
                        let Some(site) = d.sites.iter().find(|s| s.result.is_some()) else {
                            continue;
                        };
                        let op = match name {
                            "saving" => "pending",
                            "saveFailed" => "failed",
                            _ => "failure",
                        };
                        (op, vec![site.pending.unwrap().0, site.result.unwrap().0])
                    }
                    _ => continue,
                };
                rows.insert(json!(["status", op, slots, p.code(derive.body)]).to_string());
            }
            if d.served.is_some() {
                let fields = p.type_(d.shape).fields;
                let mut paths = vec![String::new(); fields.len as usize];
                for candidate in [
                    "/a", "/a~0b", "/a~2", "/a~", "/id", "/id/x", "other", "/", "/x/y",
                ] {
                    if paths.len() < 2 {
                        continue;
                    }
                    paths[1] = candidate.to_string();
                    let mut text = String::new();
                    let mut meta = vec![];
                    for (id, path) in fields.iter().zip(&paths) {
                        let field = p.field(id);
                        let start = text.len();
                        text.push_str(if path.is_empty() {
                            p.str(field.name)
                        } else {
                            path
                        });
                        let kind = exact_plan::collection::row_field(p, field.ty, true)
                            .unwrap()
                            .0;
                        meta.extend([
                            u32::try_from(start).expect("projection exceeds u32"),
                            u32::try_from(text.len()).expect("projection exceeds u32"),
                            u32::from(!path.is_empty()),
                            kind as u32,
                        ]);
                    }
                    let invalid = exact_plan::collection::invalid_field_pointer(p, d.shape, &paths);
                    rows.insert(
                        json!(["paths", text, meta, invalid.map_or(0, |i| i + 1)]).to_string(),
                    );
                }
            }
            let decl = &file.collections()[0];
            let field = p
                .type_(d.shape)
                .fields
                .iter()
                .find(|&id| p.str(p.field(id).name) == decl.order)
                .unwrap_or(d.key);
            let mode = if plan.account_partition().is_some() {
                2
            } else if plan.paging().is_some() {
                1
            } else {
                0
            };
            let mut expected = vec![d.authority, mode, d.order.len() as u8];
            expected.extend(&d.order);
            rows.insert(
                json!([
                    "order",
                    d.key.0,
                    field.0,
                    decl.served.is_some(),
                    decl.order_served,
                    decl.descending,
                    decl.partition.is_some(),
                    plan.paging().is_some(),
                    expected
                ])
                .to_string(),
            );
            assert_eq!(&bytes[..4], b"EXCL");
        }
        _ => {}
    }
}

mod work;

fn boundaries(rows: &mut BTreeSet<String>) {
    use exact_plan::{
        collection::{encode_origin_order, ORIGIN},
        FieldsId,
    };
    for key in [0, 7, u32::MAX - 1] {
        for field in [key, 257] {
            for desc in [false, true] {
                let order = encode_origin_order(FieldsId(key), FieldsId(field), desc);
                let mut expected = vec![ORIGIN, 0, order.len() as u8];
                expected.extend(order);
                rows.insert(
                    json!(["order", key, field, false, false, desc, false, false, expected])
                        .to_string(),
                );
            }
        }
    }
    work::probes(rows);
}

fn flow_vectors(rows: &mut BTreeSet<String>) {
    let source = r#"component App:
  view:
    list virtualized=true height=384 estimated-item-height=48:
      for n in range(10) key=n:
        text "Row" height=20
"#;
    let run = |attrs: &str| {
        let text = source.replace("height=384 estimated-item-height=48", attrs);
        let file = contract_syntax::parse(&text).unwrap();
        let checked = contract_types::check(&file, contract_lower::tags::style).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        contract_lower::lower_with_collection_port(&checked, &analysis, None)
            .err()
            .unwrap_or_default()
    };
    for value in [
        "",
        "10px",
        "0PX 100%",
        "1% 2px 3%",
        "-1px",
        "-0px",
        "-1e-500px",
        "+1E2%",
        "1e999px",
        ".5Px",
        "1.px",
        "1x",
        "5em",
        "15 px",
        " 10px  .5%  ",
        "1e-4%",
        "20px -4%",
    ] {
        let errors = run(&format!(
            "height=384 estimated-item-height=48 reach-margin=\"{value}\""
        ));
        assert!(
            errors.iter().all(|e| e.id == "lower-reach-margin"),
            "{errors:?}"
        );
        if let Some(e) = errors.first() {
            rows.insert(json!(["notice", 19, "reach-margin", false, e.message]).to_string());
        }
        rows.insert(json!(["reach", value, if errors.is_empty() { 0 } else { 3 }]).to_string());
    }
    for (name, horizontal, attrs) in [
        (
            "estimated-item-height",
            true,
            r#"height=384 display="flex" estimated-item-height=48"#,
        ),
        (
            "estimated-item-width",
            false,
            "height=384 estimated-item-width=48",
        ),
    ] {
        let errors = run(attrs);
        assert_eq!(errors[0].id, "lower-collection-estimate");
        rows.insert(json!(["notice", 4, name, horizontal, errors[0].message]).to_string());
    }
    for (name, value, horizontal) in [
        ("display", "grid", false),
        ("flex-direction", "column", false),
        ("flex-direction", "column", true),
        ("scroll-restoration", "invalid", false),
        ("scroll-start", "end", false),
        ("scroll-start", "invalid", false),
        ("scroll-restoration", "manual", false),
        ("flex-wrap", "wrap", true),
        ("flex-wrap", "nowrap", true),
        ("direction", "rtl", true),
        ("justify-content", "center", true),
        ("justify-content", "normal", true),
        ("position", "sticky", false),
        ("position", "absolute", false),
        ("position", "relative", false),
        ("overflow", "hidden", false),
        ("overflow-x", "auto", false),
        ("overflow-y", "hidden", false),
        ("overflow-x", "hidden", false),
        ("overflow-y", "auto", false),
        ("overflow-x", "scroll", true),
        ("overflow-y", "hidden", true),
        ("overflow-x", "hidden", true),
        ("overflow", "auto", false),
    ] {
        let axis = if horizontal {
            "display=\"flex\" estimated-item-width=48"
        } else {
            "estimated-item-height=48"
        };
        let errors = run(&format!("height=384 {axis} {name}=\"{value}\""));
        let id = errors.first().map_or("", |e| e.id);
        assert!(
            matches!(id, "" | "lower-collection-flow" | "lower-attr-value"),
            "{name} {errors:?}"
        );
        if let Some(e) = errors.first() {
            let code = match name {
                "display" => 1,
                "flex-direction" if horizontal => 3,
                "flex-direction" => 2,
                "scroll-restoration" => 5,
                "scroll-start" => 6,
                "flex-wrap" => 11,
                "justify-content" => 12,
                "direction" => 13,
                "position" if value == "sticky" => 15,
                "position" => 16,
                _ => 0,
            };
            if code != 0 {
                rows.insert(json!(["notice", code, name, horizontal, e.message]).to_string());
            }
        }
        rows.insert(json!(["axis", name, value, horizontal, id]).to_string());
    }
}

fn type_tag(ty: &contract_types::Ty) -> u32 {
    use contract_syntax::IdCarrier;
    use contract_types::Ty;
    match ty {
        Ty::String => 1,
        Ty::Number => 2,
        Ty::Bool => 3,
        Ty::Enum(_) => 4,
        Ty::Id(_, IdCarrier::String) => 5,
        Ty::Id(_, IdCarrier::Number) => 6,
        Ty::Option(inner) => 8 + type_tag(inner),
        _ => 0,
    }
}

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
        words.extend([0, e.id.len() as u32, e.id.len() as u32, data.len() as u32]);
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
    let words = actions::writes(&writes);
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
            let d = plan.declaration();
            let p = plan.plan();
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
                            start as u32,
                            text.len() as u32,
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
            let decl=&file.collections()[0];
            let field=p.type_(d.shape).fields.iter().find(|&id|p.str(p.field(id).name)==decl.order).unwrap_or(d.key);
            let mode=if plan.account_partition().is_some(){2}else if plan.paging().is_some(){1}else{0};
            let mut expected=vec![d.authority,mode,d.order.len() as u8];
            expected.extend(&d.order);
            rows.insert(json!(["order",d.key.0,field.0,decl.served.is_some(),decl.order_served,decl.descending,decl.partition.is_some(),plan.paging().is_some(),expected]).to_string());
            assert_eq!(&bytes[..4],b"EXCL");
        }
        _ => {}
    }
}

mod work;

fn boundaries(rows:&mut BTreeSet<String>) {
    use exact_plan::{FieldsId,collection::{encode_origin_order,ORIGIN}};
    for key in [0,7,u32::MAX-1] {
        for field in [key,257] {
            for desc in [false,true] {
                let order=encode_origin_order(FieldsId(key),FieldsId(field),desc);
                let mut expected=vec![ORIGIN,0,order.len() as u8];
                expected.extend(order);
                rows.insert(json!(["order",key,field,false,false,desc,false,false,expected]).to_string());
            }
        }
    }
    work::probes(rows);
}

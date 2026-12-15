use api::Until;
use exact_plan::Plan;
use serde_json::json;
use std::path::Path;
fn strings(xs: &[&str]) -> Vec<String> {
    xs.iter().map(|s| s.to_string()).collect()
}
fn paths(p: &Plan, names: &[&str]) {
    let result = observed::paths(&p.encode(), &strings(names));
    let derives: Vec<_> = p.derives.iter().map(|d| p.str(d.name)).collect();
    let slots: Vec<_> = p.slots.iter().map(|s| p.str(s.name)).collect();
    let resources: Vec<_> = p.resources.iter().map(|s| p.str(s.name)).collect();
    let mutations: Vec<_> = p.mutations.iter().map(|s| p.str(s.name)).collect();
    let mut pool = vec![];
    let mut rows = vec![];
    for d in &p.derives {
        let body = p.code(d.body);
        rows.extend([
            pool.len() as u32,
            body.len() as u32,
            d.owner.map_or(u32::MAX, |id| id.0),
            d.unsettled as u32,
            d.ty.0,
        ]);
        pool.extend_from_slice(body);
    }
    println!(
        "{}",
        json!(["paths", names, derives, slots, resources, mutations, rows, pool, result])
    );
}
fn read(p: &Plan, names: &[&str], paths: &[&str], values: &[&str]) {
    for (path, value) in paths.iter().zip(values) {
        let Some(slot) = p.slots.iter().find(|r| p.str(r.name) == *path) else {
            continue;
        };
        let c = columns::Columns::read(p).unwrap();
        let mut meta = 0;
        let result =
            exact_plan_observe::decode_observed(p, slot.ty, value, |examined| meta = examined + 1);
        let (mut data, mut text) = (vec![], vec![]);
        if let Some(v) = result {
            columns::pack(&v, &mut data, &mut text).unwrap();
        }
        println!(
            "{}",
            json!(["decode", value, slot.ty.0, c.types, c.fields, c.names, meta, data, text])
        );
    }
    let result = observed::observed(
        &p.encode(),
        &strings(names),
        &strings(paths),
        &strings(values),
    );
    let slots: Vec<_> = p.slots.iter().map(|s| p.str(s.name)).collect();
    let flags: Vec<_> = p.slots.iter().map(|s| s.owner.is_some() as u8).collect();
    let derives: Vec<_> = p.derives.iter().map(|s| p.str(s.name)).collect();
    let types: Vec<_> = p
        .derives
        .iter()
        .map(|s| p.type_(s.ty).kind as u32)
        .collect();
    println!(
        "{}",
        json!(["read", names, paths, values, slots, flags, derives, types, result])
    );
}
fn admission(app: &Path, x: &str, boolean: bool) {
    let result = condition::checked(app, x, boolean);
    let probe = format!("component Probe\n  derive observation = {x}\n  view\n    text \"\"\n");
    let parsed = contract_syntax::parse(&probe).unwrap();
    let root = &parsed.components[0];
    let op = match &root.derives[0].expr {
        contract_syntax::Expr::Binary(op, ..) => *op as u32,
        _ => u32::MAX,
    };
    let shape = [
        root.derives.len() as u32,
        root.states.len() as u32,
        root.view.len() as u32,
        op,
    ];
    let answer = match result {
        Ok(Until::State {
            plan, names, read, ..
        }) => {
            use std::io::Write;
            let file = std::env::var_os("WAIT_IMAGES");
            if let Some(path) = file {
                let mut f = std::fs::OpenOptions::new()
                    .append(true)
                    .create(true)
                    .open(path)
                    .unwrap();
                f.write_all(&(plan.len() as u64).to_le_bytes()).unwrap();
                f.write_all(&plan).unwrap();
            }
            let p = Plan::decode(&plan).unwrap();
            let row = p
                .derives
                .iter()
                .find(|r| p.str(r.name) == names[0])
                .unwrap();
            let kind = p.type_(row.ty).kind as u32;
            paths(&p, &names.iter().map(String::as_str).collect::<Vec<_>>());
            json!([kind, names, read.paths, read.schema, plan.len()])
        }
        Ok(_) => unreachable!(),
        Err(e) => json!(e.replace(app.to_str().unwrap(), "<app>")),
    };
    println!("{}", json!(["compile", x, boolean, probe, shape, answer]));
}
fn main() {
    let app = Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps/notes");
    for x in [
        "draft == Draft.Clean",
        "(1 + 2) == 3",
        "draft == Draft.Editing(openId, \"ready\")",
        "draft",
        "undeclaredName == true",
        "title == \"ready\"",
        "draft == Draft.Editing(openId, \"ready\") && isOpen",
        "true",
        "false",
        "(( 2 <= 3 ))",
        "1 != 0",
        "3 >= 4",
        "2 > 1",
        "1 < 3",
        "true\n  derive other = false",
        "true\n  state extra = false",
    ] {
        admission(&app, x, true);
    }
    admission(&app, "draft", false);
    let rows = Path::new(env!("OUT_DIR")).join("row-app");
    std::fs::create_dir_all(&rows).unwrap();
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/support/state-records.contract"
    ));
    std::fs::write(rows.join("app.contract"), source).unwrap();
    for x in ["label == \"Ready\"", "label == \"Changed\""] {
        admission(&rows, x, true);
    }
    for (x, v) in [
        ("draft == \"ready\"", vec!["true", "\"ready\"", "\"ready\""]),
        (
            "draft == \"ready\"",
            vec!["false", "\"ready\"", "\"ready\""],
        ),
        ("draft == \"ready\"", vec!["false", "\"\"", "\"ready\""]),
        ("none", vec![]),
        ("π", vec!["true"]),
        ("x", vec!["True"]),
        ("x", vec!["true!"]),
        ("x", vec!["true", "1"]),
        ("x", vec!["false", "1", "2", "3"]),
        ("x", vec![""]),
        ("x", vec!["tru"]),
    ] {
        println!(
            "{}",
            json!(["observation", x, v, condition::observation(x, strings(&v))])
        );
    }
    let choice = include_str!(concat!(env!("OUT_DIR"), "/fixture0"));
    let p = contract::compile(choice).unwrap();
    paths(&p, &["north"]);
    for v in [
        r#"["north"]"#,
        r#"["west"]"#,
        r#"["south"]"#,
        "[]",
        "null",
        "",
    ] {
        read(&p, &["north"], &["choice"], &[v]);
    }
    read(&p, &["north"], &["choice"], &[]);
    read(&p, &["north"], &[], &["null"]);
    read(&p, &["missing"], &[], &[]);
    read(&p, &[], &[], &[]);
    read(
        &p,
        &["north"],
        &["choice", "choice"],
        &[r#"["north"]"#, "null"],
    );
    let record = contract::compile(source).unwrap();
    for v in [
        r#"[["Ready",1,["start"]]]"#,
        r#"[["Ready",1]]"#,
        r#"[["Changed",2,["end"]]]"#,
    ] {
        read(&record, &["ready"], &["rows"], &[v]);
        read(&record, &["label"], &["rows"], &[v]);
    }
    let group = contract::compile(include_str!(concat!(env!("OUT_DIR"), "/fixture1"))).unwrap();
    for v in ["[[[1,2]]]", "[[[1,2,3]]]", "[[[1]],[[2]],[[3]]]"] {
        read(&group, &["ready"], &["rows"], &[v])
    }
    let page = contract::compile(include_str!(concat!(env!("OUT_DIR"), "/fixture2"))).unwrap();
    for n in ["available", "full", "loading", "error", "detail"] {
        paths(&page, &[n])
    }
    let p=contract::compile("component App:\n  state z = 2\n  state a = 1\n  derive total = z + a\n  derive test = total == total\n  view:\n    text total.toString()\n").unwrap();
    for names in [
        vec![],
        vec!["total"],
        vec!["test", "total"],
        vec!["bad", "test"],
        vec!["total", "bad"],
    ] {
        paths(&p, &names)
    }
    for names in [vec!["total"], vec!["test", "total"], vec!["test", "bad"]] {
        read(&p, &names, &["a", "z"], &["2", "3"])
    }
    for (state, a) in [
        (false, Ok(vec![])),
        (false, Err("bad".to_string())),
        (true, Err("host".into())),
        (true, Ok(vec![])),
        (true, Ok(strings(&["1", "2"]))),
    ] {
        let until = if state {
            Until::State {
                expression: "total == total".into(),
                plan: p.encode(),
                names: strings(&["test"]),
                read: exact_session_host::StateRead {
                    paths: strings(&["a", "z"]),
                    schema: String::new(),
                },
            }
        } else {
            Until::Presented(None)
        };
        println!(
            "{}",
            json!([
                "evaluate",
                state,
                a,
                condition::values(&until, a.clone()),
                condition::evaluate(&until, a.clone())
            ])
        );
    }
}

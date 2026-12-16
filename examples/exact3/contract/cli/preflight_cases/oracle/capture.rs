use contract::PreflightDiagnostic as Issue;
use serde_json::{json, Value};
use std::{fs, path::Path, io::Write};

fn record(mut value: Value) {
    value["case"] = std::thread::current().name().unwrap().into();
    let mut file = fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var_os("CAPTURE").unwrap()).unwrap();
    writeln!(file, "{value}").unwrap();
}

fn batch(rows: Vec<Issue>) {
    let mut order: Vec<_> = (0..rows.len()).collect();
    order.sort_by_key(|&i| &rows[i]);
    order.dedup_by_key(|i| &rows[*i]);
    record(json!({"rows": rows.iter().map(Issue::to_json).collect::<Vec<_>>(), "order": order}));
}

#[test]
fn seeded_order() {
    let mut seed = 12345u32;
    let mut word = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ["", "a", "aa", "b", "é", "ø", "a/b", "a-b"][(seed>>29) as usize].to_owned()
    };
    for n in 0..12 {
        let mut rows = Vec::new();
        for i in 0..n {
            let mut item = Issue {code: word(), file: word().into(), pointer: word(),
                remedy: word(), name: Some(word())};
            rows.push(duplicate(&item));
            match i % 6 {
                0 => item.name = None,
                1 => item.remedy.push('x'),
                2 => item.pointer = word(),
                3 => item.file = word().into(),
                4 => item.name = Some(word()),
                _ => (),
            }
            rows.push(item);
        }
        batch(rows);
    }
}

fn command(root: &Path, args: &[&str], output: &std::process::Output) {
    let rows: Value = serde_json::from_slice(&output.stdout).unwrap();
    let normalize = |s: &str| s.replace(root.to_str().unwrap(), "$app")
        .replace(std::env::var("EXACT_ROOT").unwrap().as_str(), "$root");
    let read = |p: &str| fs::read_to_string(root.join(p)).ok();
    record(json!({"args": args, "status": output.status.code(),
        "source": read("app.contract"), "manifest": read("app.json"),
        "reply": serde_json::from_str::<Value>(&normalize(&rows.to_string())).unwrap()}));
    if args[0] == "preflight" {
        let mut diagnostics = Vec::new();
        for row in rows.as_array().unwrap().iter().rev() {
            let field = |k: &str| normalize(row[k].as_str().unwrap());
            diagnostics.push(Issue { code: field("code"), file: field("file").into(),
                pointer: field("pointer"), remedy: field("remedy"),
                name: row["name"].as_str().map(normalize) });
        }
        if let Some(first) = diagnostics.first().map(duplicate) { diagnostics.push(first); }
        batch(diagnostics);
    }
}

fn duplicate(r: &Issue) -> Issue {
    Issue {code:r.code.clone(), file:r.file.clone(), pointer:r.pointer.clone(),
        remedy:r.remedy.clone(), name:r.name.clone()}
}

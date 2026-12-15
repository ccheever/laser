use super::*;
use std::io::Write;
#[test]
fn vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_LOCAL").unwrap()).unwrap();
    let mut b = exact_plan::builder::PlanBuilder::new(0, 0);
    let unit = b.primitive(exact_plan::TypeKind::Unit);
    let ops = [
        ("local/m", "send", true),
        ("remote/m", "send", true),
        ("local/m", "read", false),
        ("local/m", "bad.op", true),
    ];
    for (i, (pkg, op, send)) in ops.iter().copied().enumerate() {
        let id = b.source(&format!("entry{i}"), &[], unit);
        b.module(id, ("bridge", pkg), op, send, false, "", "", "");
    }
    let plan = b.finish().unwrap();
    let mut h = Host::new(&plan).unwrap();
    for (i, (pkg, op, send)) in ops.iter().copied().enumerate() {
        let allowed = h.allowed.contains_key(&format!("{pkg}#{op}"));
        writeln!(f,"@export_abi\npub fn test_ibx_allowed_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ibx_local_allowed(package: b{pkg:?}, op: b{op:?}, send: {send})=={allowed}").unwrap();
    }
    h.allowed.insert("broken".into(), (None, Shape::Unit));
    h.allowed
        .insert("local/m#number".into(), (Some(Shape::Number), Shape::Unit));
    h.response = Some("ready".into());
    for (i, (op, text)) in [
        ("poll", ""),
        ("bad", "{}"),
        ("broken", "{}"),
        ("local/m#send", "null"),
        ("local/m#send", "{}"),
        ("local/m#number", "1"),
    ]
    .into_iter()
    .enumerate()
    {
        let known = h.allowed.contains_key(op);
        let options = h.allowed.get(op).is_some_and(|p| p.0.is_some());
        let result = match h.request(op, text) {
            Ok(v) if v == "ready" => 1,
            Err(e) if e.starts_with("undeclared") => 2,
            Err(e) if e == "invalid local operation" => 3,
            Err(e) if e.ends_with("takes no arguments") => 4,
            Ok(_) => {
                if h.requests.last().unwrap().args == Value::list(Vec::new()).to_bytes() {
                    6
                } else {
                    5
                }
            }
            other => panic!("{other:?}"),
        };
        writeln!(f,"@export_abi\npub fn test_ibx_op_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ibx_local_op(op: b{op:?}, text: b{text:?}, known: {known}, options: {options})=={result}").unwrap();
    }
}

#[path = "digest.rs"]
mod digest;
use exact_plan::{self as plan, table_id};
use serde_json::{json, Value};
use std::fmt::Write;

fn literal(b: &[u8]) -> String {
    let mut s = String::from("b\"");
    for x in b {
        write!(s, "\\x{x:02x}").unwrap();
    }
    s.push('"');
    s
}

fn case(id: &str, v: &Value, tables: &[usize], full: bool) {
    let raw = serde_json::to_vec(v).unwrap();
    let mut want = Vec::new();
    want.extend(digest::core_abi_digest(v.clone()).to_le_bytes());
    if full {
        want.extend(digest::digest(v.clone()).to_le_bytes());
    }
    for &i in tables {
        want.push(u8::try_from(i).unwrap());
        let hash = digest::table_digest(&v["tables"][i], &v["opcodes"]);
        if id == "prose" {
            assert_eq!(hash, table_id::table_digest(u8::try_from(i).unwrap()));
        }
        want.extend(hash.to_le_bytes());
    }
    println!("pub fn test_plan_digest_{id}() -> bool:\n\tfacets no_gc, fuel\n\treturn plan_schema_replay(input: {}, want: {}, full: {full})",literal(&raw),literal(&want));
}

fn audit(id: &str, v: &Value, mode: u32, index: usize, panic: bool) {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = std::panic::catch_unwind(|| match mode {
        0 => digest::digest(v.clone()),
        1 => digest::core_abi_digest(v.clone()),
        2 => digest::table_digest(&v["tables"][index], &v["opcodes"]),
        _ => unreachable!(),
    });
    std::panic::set_hook(prev);
    assert_eq!(result.is_err(), panic, "{id}");
    let want = result.map(|n| n.to_le_bytes().to_vec()).unwrap_or_default();
    let raw = serde_json::to_vec(v).unwrap();
    println!("pub fn test_plan_audit_{id}() -> bool:\n\tfacets no_gc, fuel\n\treturn plan_schema_audit(input: {}, want: {}, mode: {mode}, id: {index})", literal(&raw), literal(&want));
}

fn main() {
    let value: Value = serde_json::from_slice(include_bytes!("format.json")).unwrap();
    assert_eq!(digest::core_abi_digest(value.clone()), plan::FORMAT_DIGEST);
    case("original", &value, &[], true);
    let mut v = value.clone();
    v["_about"] = json!({"rewritten": ["prose"]});
    v["tables"][0]["_new_note"] = json!("a row description");
    v["tables"][0]["fields"][0]["_comment"] = json!("a field description");
    v["header"][3].as_object_mut().unwrap().remove("_comment");
    case(
        "prose",
        &v,
        &(0..table_id::COUNT).collect::<Vec<_>>(),
        false,
    );
    for (id, i) in [("optional", table_id::LIST_MAXIMA as usize), ("row", 0)] {
        let mut v = value.clone();
        v["tables"][i]["fields"][0]["codec"] = json!("u16");
        case(id, &v, &[i], false);
    }
    let mut v = value;
    let op = v["opcodes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["name"] == "MoreResource")
        .unwrap();
    assert_eq!(op["format_extension"], "resource_pages");
    op["operands"][0] = json!("idx:mutations");
    case("pages", &v, &[table_id::RESOURCE_PAGES as usize], false);
    let mut original: Value = serde_json::from_slice(include_bytes!("format.json")).unwrap();
    let tables = original["tables"].as_array_mut().unwrap();
    let index = tables.len();
    tables.push(json!({"name":null,"fields":[]}));
    audit("pinned_null_name", &original, 2, index, false);
    println!("// short");
    let mut seed = 0xa110ce_u32;
    for i in 0..8 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let v = json!({"_skip":7,"a":[{"a":0,"_hidden":[true],"z":"你好"}],
            "opcodes":[{"name":"core"},{"name":"a","format_extension":"x"},{"name":"b","format_extension":"x"}],
            "tables":[{"name":"y","_last":"!"},{"format_extension":true,"name":"x","z":seed}],"z":[null,2.5]});

        case(&format!("seed{i}"), &v, &[0, 1], true);
    }
    let edges = json!({
        "tables":[{"name":"a","op":0,"format_extension":false},
                  {"name":"b","opcodes":[1],"z":0}, {"name":"c"}],
        "opcodes":[{"format_extension":null},{"format_extension":"a"},
                   {"format_extension":"b"},{"format_extension":"c"}]
    });
    case("edges", &edges, &[0, 1, 2], true);
    for (id, ext, panic) in [
        ("scalar_null", Value::Null, true),
        ("scalar_bool", json!(false), false),
    ] {
        audit(
            id,
            &json!({"a":1,"tables":[false],"p":2,"opcodes":[{"format_extension":ext},{"format_extension":"😀"}],"z":3,"_z":4}),
            2,
            0,
            panic,
        );
    }
    audit("empty", &json!({}), 1, 0, false);
    let only = json!({"tables":[{"name":"a"}]});
    audit("no_opcodes", &only, 1, 0, false);
    audit("missing_ops_refusal", &only, 2, 0, true);
    audit("no_tables", &json!({"opcodes":[]}), 1, 0, false);
    audit("null_root", &Value::Null, 1, 0, false);
    for (i, root) in [json!(7), json!([]), json!("bad"), json!(false)]
        .iter()
        .enumerate()
    {
        audit(&format!("root{i}"), root, 1, 0, true);
    }
    audit(
        "ordered",
        &json!({"a":2,"op":0,"opcodes2":true,"tab":4,"tables2":"q","z":1}),
        1,
        0,
        false,
    );
    audit(
        "nonnull_ops",
        &json!({"opcodes":[{"format_extension":false},{"format_extension":4},{"format_extension":{}},{"format_extension":[]},{"format_extension":null}],"tables":[]}),
        1,
        0,
        false,
    );
    audit(
        "mixed_ext",
        &json!({"tables":[{"format_extension":"x"},{"format_extension":null},{"format_extension":true},{"format_extension":3}],"opcodes":[]}),
        1,
        0,
        false,
    );
    audit(
        "table_last_prose",
        &json!({"opcodes":[],"tables":[{"A":1,"_p":2}]}),
        2,
        0,
        false,
    );
    audit("last_prose", &json!({"A":1,"_last":true}), 0, 0, false);
    audit(
        "missing_name",
        &json!({"tables":[{"fields":[]}],"opcodes":[{},{"format_extension":null}]}),
        2,
        0,
        false,
    );
    audit(
        "null_name",
        &json!({"tables":[{"name":null}],"opcodes":[{},{"format_extension":null}]}),
        2,
        0,
        false,
    );
    audit("bad_ops", &json!({"tables":[{}],"opcodes":{}}), 2, 0, true);
    audit(
        "null_table",
        &json!({"tables":[null],"opcodes":[{}]}),
        2,
        0,
        false,
    );
    audit(
        "scalar_table",
        &json!({"tables":[42],"opcodes":[]}),
        2,
        0,
        false,
    );
    audit(
        "scalar_refusal",
        &json!({"tables":[42],"opcodes":[{}]}),
        2,
        0,
        true,
    );
    audit(
        "structured",
        &json!({"tables":[{"name":{"_k":1}}],"opcodes":[{"format_extension":{"_k":2}},{"format_extension":{"_k":1}}]}),
        2,
        0,
        false,
    );
    for (id, name, other) in [
        ("signed_zero", json!(0.0), json!(-0.0)),
        (
            "nested_zero",
            json!({"n":[-0.0,0.0]}),
            json!({"n":[0.0,-0.0]}),
        ),
        ("zero_text", json!("0.0"), json!("-0.0")),
        ("zero_integer", json!(0), json!(-0.0)),
        ("nonzero", json!(0.01), json!(-0.01)),
    ] {
        audit(
            id,
            &json!({"tables":[{"name":name}],"opcodes":[{"format_extension":other}]}),
            2,
            0,
            false,
        );
    }
    println!("// rows");
    rows();
    metadata();
}

fn rows() {
    use plan::{BindingKind, BindingsRow, Code};
    let mut plan = plan::Plan::default();
    let mut seed = 0x54a11_u32;
    let mut input = vec![];
    for (j, n) in [0, 1, 2, 15, 33].into_iter().enumerate() {
        while plan.bindings.len() < n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let row = BindingsRow {
                kind: BindingKind::from_wire((seed & 1) as u8).unwrap(),
                id: seed as u16,
                expr: Code {
                    offset: seed,
                    len: !seed,
                },
                written: seed & 2 != 0,
            };
            input.push(row.kind as u8);
            input.extend(row.id.to_le_bytes());
            input.extend(row.expr.offset.to_le_bytes());
            input.extend(row.expr.len.to_le_bytes());
            input.push(row.written as u8);
            plan.bindings.to_mut().push(row);
        }
        let mut iter = plan.bindings.iter();
        let mut want = vec![];
        for i in 0..n {
            assert_eq!(iter.len(), n - i);
            let row = if i % 2 == 0 {
                iter.next()
            } else {
                iter.next_back()
            }
            .unwrap();
            want.push(row.kind as u8);
            want.extend(row.id.to_le_bytes());
            want.extend(row.expr.offset.to_le_bytes());
            want.extend(row.expr.len.to_le_bytes());
            want.push(row.written as u8);
        }
        assert_eq!(plan.bindings.get(usize::MAX), None);
        println!("pub fn test_plan_schema_rows_{j}() -> bool:\n\tfacets no_gc, fuel\n\treturn plan_schema_row_replay(data: {}, want: {})", literal(&input),literal(&want));
    }
}

fn metadata() {
    use plan::Operand::*;
    let raw = include_bytes!("format.json");
    let mut want = plan::FORMAT_VERSION.to_le_bytes().to_vec();
    for mask in [
        table_id::BASE_MASK,
        table_id::COMPONENT_MASK,
        table_id::FRAMES_MASK,
        table_id::PAGINATED_MASK,
        table_id::CORE_MASK,
        table_id::OPTIONAL_MASK,
        table_id::ALL_MASK,
    ] {
        want.extend(mask.to_le_bytes());
    }
    fn text(dst: &mut Vec<u8>, s: &str) {
        dst.push(s.len().try_into().unwrap());
        dst.extend(s.as_bytes());
    }
    want.push(u8::try_from(plan::Opcode::ALL.len()).unwrap());
    for i in 0..plan::Opcode::ALL.len() {
        let op = plan::Opcode::from_wire(u8::try_from(i).unwrap()).unwrap();
        text(&mut want, &format!("{op:?}"));
        want.push(u8::try_from(op.operands().len()).unwrap());
        for arg in op.operands() {
            let (tag, name) = match arg {
                U8 => (1, ""),
                U16 => (2, ""),
                U32 => (3, ""),
                F64 => (4, ""),
                Str => (5, ""),
                Enum(n) => (6, *n),
                Idx(n) => (7, *n),
            };
            want.push(tag);
            text(&mut want, name);
        }
    }
    want.push(u8::try_from(plan::Stdlib::ALL.len()).unwrap());
    for f in plan::Stdlib::ALL {
        text(&mut want, f.name());
        want.extend([
            u8::try_from(f.arity()).unwrap(),
            u8::try_from(f.min_arity()).unwrap(),
            f.localized() as u8,
        ]);
        for n in 0..=f.arity() + 1 {
            want.push(u8::try_from(f.omitted(n).len()).unwrap());
        }
        text(&mut want, f.returns());
        for d in f.defaults() {
            want.push(matches!(d, plan::StdlibDefault::Str("")) as u8);
        }
    }
    println!("// metadata\npub fn test_plan_schema_metadata() -> bool:\n\tfacets no_gc, fuel\n\treturn plan_schema_fixture(input: {}, want: {})",literal(raw),literal(&want));
}

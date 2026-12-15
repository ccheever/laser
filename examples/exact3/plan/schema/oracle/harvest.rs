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

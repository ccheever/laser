//! Rust oracle for shared/values.lsrk. Prints (stdout) K tests without
//! their import lines; shared/check.py adds those with publish.importing.
//!
//! test_plan_shared_values_wire: each sample value built through the
//! published constructors must give Rust's to_bytes, Debug ({:?} and
//! {:#?}), untyped_json, readers and equality, and read back equal.
//! test_plan_shared_values_holds: aliases. Retain and release must move
//! strong counts as Rust's clone and drop do; identity, pointer equality,
//! Str and Items views, ordering and hashing must agree with Rust.
//! test_plan_shared_values_refusal: truncated bytes give Rust's first
//! refusal; a node or text budget below the value refuses as Rust's
//! from_bytes_bounded returns None; bad items are refused.
//!
//! usage: value_fixture > body.lsrk
use exact_plan::value::{push_json_number, quote_json, untyped_json};
use exact_plan::{Items, PlanError, Str, Value};
use std::fmt::Write;

fn literal(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        write!(s, "\\x{b:02x}").unwrap();
    }
    s.push('"');
    s
}

/// PlanError's variant as the K tag constant (Truncated -> PLAN_TRUNCATED).
fn tag(e: &PlanError) -> String {
    let debug = format!("{e:?}");
    let name: String = debug.chars().take_while(|c| c.is_alphanumeric()).collect();
    let mut out = String::from("PLAN");
    for c in name.chars() {
        if c.is_uppercase() {
            out.push('_');
        }
        out.push(c.to_ascii_uppercase());
    }
    out
}

fn variant(v: &Value) -> u32 {
    match v {
        Value::Number(_) => 0,
        Value::Bool(_) => 1,
        Value::HeapStr(_) => 2,
        Value::InlineStr(_) => 3,
        Value::Unit => 4,
        Value::Option(_) => 5,
        Value::List(_) => 6,
        Value::Record(_) => 7,
    }
}

/// K statements building v; returns the name of the K local holding it.
fn build(v: &Value, k: &mut String, n: &mut usize) -> String {
    *n += 1;
    let name = format!("v{n}");
    let expr = match v {
        Value::Number(x) => format!("plan_value_number({})", x.to_bits()),
        Value::Bool(b) => format!("plan_value_bool({b})"),
        Value::HeapStr(_) | Value::InlineStr(_) => format!(
            "plan_value_str(edit slots:, edit cells:, s: {})",
            literal(v.as_str().unwrap().as_bytes())
        ),
        Value::Unit => "plan_value_unit()".to_string(),
        Value::Option(None) => "plan_value_none()".to_string(),
        Value::Option(Some(child)) => {
            let c = build(child, k, n);
            format!("plan_value_some(edit slots:, edit cells:, child: {c})")
        }
        Value::List(items) | Value::Record(items) => {
            let children: Vec<String> = items.as_slice().iter().map(|c| build(c, k, n)).collect();
            writeln!(k, "\tvar a{n}: Arena[PlanValue]=arena_new(0)").unwrap();
            for c in &children {
                writeln!(k, "\tif not a{n}.push({c}): return false").unwrap();
            }
            let kind = if matches!(v, Value::List(_)) { "list" } else { "record" };
            format!("plan_value_{kind}(edit slots:, edit cells:, src: a{n})")
        }
    };
    writeln!(k, "\tlet {name}={expr}").unwrap();
    name
}

fn samples() -> Vec<Value> {
    vec![
        Value::Number(2.5),
        Value::Number(-0.0),
        Value::Number(1e21),
        Value::Bool(true),
        Value::Bool(false),
        Value::Unit,
        Value::NONE,
        Value::some(Value::Number(4.0)),
        Value::str("hi"),
        Value::str("text with \"quotes\" and a\nline break, longer than inline"),
        Value::list(vec![Value::Number(1.0), Value::str("x"), Value::Bool(true)]),
        Value::record(vec![
            Value::str("Mountain View"),
            Value::list(vec![]),
            Value::some(Value::Unit),
            Value::record(vec![Value::Number(0.1), Value::NONE]),
        ]),
    ]
}

fn store(k: &mut String) {
    k.push_str("\tvar slots: Arena[PlanValuesSlot]=arena_new(0)\n\tvar cells: Arena[PlanValue]=arena_new(0)\n");
}

fn wire_test(k: &mut String) {
    let values = samples();
    // One test per sample keeps each wasm32 frame under 64 KiB.
    for (i, v) in values.iter().enumerate() {
        let j = (i + 1) % values.len();
        writeln!(k, "pub fn test_plan_shared_values_wire_{i}() -> bool:\n\tfacets no_gc, fuel").unwrap();
        store(k);
        let mut n = 0;
        let x = &build(v, k, &mut n);
        let next = build(&values[j], k, &mut n);
        let bytes = v.to_bytes();
        let debug = format!("{v:?}");
        let pretty = format!("{v:#?}");
        let mut json = String::new();
        untyped_json(v, &mut json);
        writeln!(k, "\t// {}", debug.replace('\n', " ")).unwrap();
        writeln!(k, "\tif plan_value_tag({x})!={}: return false", variant(v)).unwrap();
        writeln!(
            k,
            "\tvar b{i}: Arena[u8]=arena_new(0)\n\tif not plan_value_to_bytes(slots:, cells:, v: {x}, edit dst: b{i}) or not plan_fixture_same(a: b{i}, skip: 0, b: {}): return false",
            literal(&bytes)
        )
        .unwrap();
        writeln!(
            k,
            "\tvar e{i}: Arena[u8]=arena_new(0)\n\tif not e{i}.push(7) or not plan_value_encode(slots:, cells:, v: {x}, edit dst: e{i}) or not plan_fixture_same(a: e{i}, skip: 1, b: {}): return false",
            literal(&bytes)
        )
        .unwrap();
        writeln!(
            k,
            "\tvar d{i}: Arena[u8]=arena_new(0)\n\tif not plan_value_debug(slots:, cells:, v: {x}, pretty: false, edit dst: d{i}) or not plan_fixture_same(a: d{i}, skip: 0, b: {}): return false",
            literal(debug.as_bytes())
        )
        .unwrap();
        writeln!(
            k,
            "\tvar p{i}: Arena[u8]=arena_new(0)\n\tif not plan_value_debug(slots:, cells:, v: {x}, pretty: true, edit dst: p{i}) or not plan_fixture_same(a: p{i}, skip: 0, b: {}): return false",
            literal(pretty.as_bytes())
        )
        .unwrap();
        writeln!(
            k,
            "\tvar j{i}: Arena[u8]=arena_new(0)\n\tif not plan_untyped_json(slots:, cells:, v: {x}, edit dst: j{i}) or not plan_fixture_same(a: j{i}, skip: 0, b: {}): return false",
            literal(json.as_bytes())
        )
        .unwrap();
        writeln!(
            k,
            "\tvar r{i}=plan_reader_new()\n\tlet back{i}=plan_value_from_bytes(edit slots:, edit cells:, edit r: r{i}, data: {})\n\tif not plan_value_eq(slots:, cells:, a: back{i}, b: {x}): return false",
            literal(&bytes)
        )
        .unwrap();
        writeln!(
            k,
            "\tvar q{i}=plan_reader_new()\n\tlet read{i}=plan_value_decode(edit slots:, edit cells:, edit r: q{i}, data: {})\n\tif not plan_value_eq(slots:, cells:, a: read{i}, b: back{i}): return false",
            literal(&bytes)
        )
        .unwrap();
        // Equality against the next sample, as Rust answers it.
        writeln!(k, "\tif plan_value_eq(slots:, cells:, a: {x}, b: {next})!={}: return false", *v == values[j]).unwrap();
        writeln!(k, "\tif plan_value_is_str({x})!={}: return false", v.is_str()).unwrap();
        if let Some(x2) = v.as_number() {
            let lit = format!("{x2:?}");
            if !lit.contains('e') && !lit.contains('-') {
                writeln!(k, "\tif plan_value_as_number({x})!={lit}: return false").unwrap();
            }
        }
        if let Some(b) = v.as_bool() {
            writeln!(k, "\tif plan_value_as_bool({x})!={b}: return false").unwrap();
        }
        if let Some(s) = v.as_str() {
            writeln!(
                k,
                "\tvar s{i}: Arena[u8]=arena_new(0)\n\tif not plan_value_as_str(slots:, cells:, v: {x}, edit dst: s{i}) or not plan_fixture_same(a: s{i}, skip: 0, b: {}): return false",
                literal(s.as_bytes())
            )
            .unwrap();
            writeln!(k, "\tif plan_value_text_len(slots:, v: {x})!={}: return false", v.text_len()).unwrap();
            let last = s.len() - 1;
            writeln!(
                k,
                "\tif plan_value_text(slots:, cells:, v: {x}, i: {last})!={}: return false",
                s.as_bytes()[last]
            )
            .unwrap();
        }
        k.push_str("\treturn true\n\n");
    }
    // The same list through Items::from (kind 6, a list; 7, a record).
    k.push_str("pub fn test_plan_shared_values_items() -> bool:\n\tfacets no_gc, fuel\n");
    store(k);
    let mut n = 0;
    let names = [build(&values[10], k, &mut n), build(&values[11], k, &mut n)];
    let list = &values[10];
    writeln!(
        k,
        "\tvar src: Arena[PlanValue]=arena_new(0)\n\tif not src.push(plan_value_unit()) or not src.push(plan_value_number({})) or not src.push(plan_value_str(edit slots:, edit cells:, s: b\"x\")) or not src.push(plan_value_bool(true)): return false",
        1.0f64.to_bits()
    )
    .unwrap();
    writeln!(
        k,
        "\tlet from=plan_items_from(edit slots:, edit cells:, src:, start: 1, len: 3, kind: 6, borrow: false)\n\tif not plan_value_eq(slots:, cells:, a: from, b: {}): return false",
        names[0]
    )
    .unwrap();
    let Value::List(items) = list else { unreachable!() };
    writeln!(
        k,
        "\tvar items: Arena[u8]=arena_new(0)\n\tif not plan_items_debug(slots:, cells:, v: from, pretty: false, edit dst: items) or not plan_fixture_same(a: items, skip: 0, b: {}): return false",
        literal(format!("{items:?}").as_bytes())
    )
    .unwrap();
    writeln!(
        k,
        "\tvar items2: Arena[u8]=arena_new(0)\n\tif not plan_items_debug(slots:, cells:, v: from, pretty: true, edit dst: items2) or not plan_fixture_same(a: items2, skip: 0, b: {}): return false",
        literal(format!("{items:#?}").as_bytes())
    )
    .unwrap();
    writeln!(
        k,
        "\tif not plan_items_eq(slots:, cells:, a: from, b: {}) or plan_items_eq(slots:, cells:, a: from, b: {}): return false",
        names[0], names[1]
    )
    .unwrap();
    let mut number = String::new();
    push_json_number(0.1, &mut number);
    let mut quoted = String::new();
    quote_json("a \"b\"\n\u{1}", &mut quoted);
    writeln!(
        k,
        "\tvar num: Arena[u8]=arena_new(0)\n\tif not plan_push_json_number(edit dst: num, bits: {}) or not plan_fixture_same(a: num, skip: 0, b: {}): return false",
        0.1f64.to_bits(),
        literal(number.as_bytes())
    )
    .unwrap();
    writeln!(
        k,
        "\tvar quoted: Arena[u8]=arena_new(0)\n\tif not plan_quote_json(s: {}, edit dst: quoted) or not plan_fixture_same(a: quoted, skip: 0, b: {}): return false",
        literal("a \"b\"\n\u{1}".as_bytes()),
        literal(quoted.as_bytes())
    )
    .unwrap();
    k.push_str("\treturn true\n\n");
}

fn holds_test(k: &mut String) {
    let long = "shared text longer than the inline cap";
    let s = Value::str(long);
    let count1 = s.str_strong_count().unwrap();
    let t = s.clone();
    let count2 = s.str_strong_count().unwrap();
    let same = Value::same_str(&s, &t);
    let ident = s.str_identity() == t.str_identity();
    drop(t);
    let count3 = s.str_strong_count().unwrap();
    let other = Value::str(long);
    let same_other = Value::same_str(&s, &other);
    let short = Value::str_shared_for_tests("hi");
    let short_count = short.str_strong_count().unwrap();
    let shared = Value::str("hi").to_shared_str().unwrap();
    let shared_count = Str::strong_count(&shared);
    let back = Value::from(shared.clone());
    let back_inline = matches!(back, Value::InlineStr(_));
    let (a, b, c) = (Str::from("apple"), Str::from("apple"), Str::from("banana"));
    let (ptr_ab, ptr_aa) = (Str::ptr_eq(&a, &b), Str::ptr_eq(&a, &a));
    let cmp = |x: &Str, y: &Str| x.cmp(y) as i32;
    let (cmp_ab, cmp_ac, cmp_ca) = (cmp(&a, &b), cmp(&a, &c), cmp(&c, &a));
    let str_debug = format!("{a:?}");
    let list = Value::list(vec![Value::Number(1.0), Value::Number(2.0)]);
    let Value::List(items) = &list else { unreachable!() };
    let items_count1 = Items::strong_count(items);
    let alias = list.clone();
    let Value::List(alias_items) = &alias else { unreachable!() };
    let items_count2 = Items::strong_count(items);
    let items_ptr = Items::ptr_eq(items, alias_items);
    let fresh = Value::list(vec![Value::Number(1.0), Value::Number(2.0)]);
    let Value::List(fresh_items) = &fresh else { unreachable!() };
    let items_ptr_fresh = Items::ptr_eq(items, fresh_items);
    let items_len = items.as_slice().len();
    drop(alias);
    let items_count3 = Items::strong_count(items);
    write!(
        k,
        "pub fn test_plan_shared_values_holds() -> bool:
\tfacets no_gc, fuel
\tvar slots: Arena[PlanValuesSlot]=arena_new(0)
\tvar cells: Arena[PlanValue]=arena_new(0)
\tlet s=plan_value_str(edit slots:, edit cells:, s: {long})
\tif plan_value_str_strong_count(slots:, v: s)!={count1}: return false
\tif not plan_value_retain(edit slots:, v: s): return false
\tif plan_value_str_strong_count(slots:, v: s)!={count2} or plan_value_same_str(a: s, b: s)!={same}: return false
\tif (plan_value_str_identity(s)==plan_value_str_identity(s))!={ident}: return false
\tif not plan_value_release(edit slots:, cells:, v: s): return false
\tif plan_value_str_strong_count(slots:, v: s)!={count3}: return false
\tlet other=plan_value_str(edit slots:, edit cells:, s: {long})
\tif plan_value_same_str(a: s, b: other)!={same_other} or plan_value_str_identity(s)==plan_value_str_identity(other): return false
\tlet short=plan_value_str_shared_for_tests(edit slots:, edit cells:, s: b\"hi\")
\tif plan_value_str_strong_count(slots:, v: short)!={short_count} or plan_value_tag(short)!=2: return false
\tlet inline=plan_value_str(edit slots:, edit cells:, s: b\"hi\")
\tlet shared=plan_value_to_shared_str(edit slots:, edit cells:, v: inline)
\tif plan_str_strong_count(slots:, v: shared)!={shared_count}: return false
\tif not plan_value_retain(edit slots:, v: shared): return false
\tlet back=plan_value_from_shared(edit slots:, cells:, v: shared)
\tif (plan_value_tag(back)==3)!={back_inline} or not plan_value_eq(slots:, cells:, a: back, b: inline): return false
\tif plan_str_strong_count(slots:, v: shared)!={shared_count}: return false
\tlet a=plan_str_new(edit slots:, edit cells:, s: b\"apple\")
\tlet b=plan_str_new(edit slots:, edit cells:, s: b\"apple\")
\tlet c=plan_str_new(edit slots:, edit cells:, s: b\"banana\")
\tif plan_str_ptr_eq(a:, b:)!={ptr_ab} or plan_str_ptr_eq(a:, b: a)!={ptr_aa}: return false
\tif plan_str_addr(a)==plan_str_addr(b) or plan_str_addr(a)!=plan_str_addr(a): return false
\tif not plan_str_eq(slots:, cells:, a:, b:) or plan_str_eq(slots:, cells:, a:, b: c): return false
\tif plan_str_cmp(slots:, cells:, a:, b:)!={cmp_ab} or plan_str_cmp(slots:, cells:, a:, b: c)!={cmp_ac} or plan_str_cmp(slots:, cells:, a: c, b: a)!={cmp_ca}: return false
\tif plan_str_hash(slots:, cells:, v: a)!=plan_str_hash(slots:, cells:, v: b) or plan_str_hash(slots:, cells:, v: a)==plan_str_hash(slots:, cells:, v: c): return false
\tvar text: Arena[u8]=arena_new(0)
\tif not plan_str_as_str(slots:, cells:, v: c, edit dst: text) or not plan_fixture_same(a: text, skip: 0, b: b\"banana\"): return false
\tvar pushed: Arena[u8]=arena_new(0)
\tif not pushed.push(7) or not plan_str_push_to(slots:, cells:, v: a, edit dst: pushed) or not plan_fixture_same(a: pushed, skip: 1, b: b\"apple\"): return false
\tvar debug: Arena[u8]=arena_new(0)
\tif not plan_str_debug(slots:, cells:, v: a, edit dst: debug) or not plan_fixture_same(a: debug, skip: 0, b: {str_debug}): return false
\tvar src: Arena[PlanValue]=arena_new(0)
\tif not src.push(plan_value_number({one})) or not src.push(plan_value_number({two})): return false
\tlet list=plan_value_list(edit slots:, edit cells:, src:)
\tlet fresh=plan_value_list(edit slots:, edit cells:, src:)
\tif plan_items_strong_count(slots:, v: list)!={items_count1}: return false
\tif not plan_value_retain(edit slots:, v: list): return false
\tif plan_items_strong_count(slots:, v: list)!={items_count2} or plan_items_ptr_eq(a: list, b: list)!={items_ptr}: return false
\tif plan_items_ptr_eq(a: list, b: fresh)!={items_ptr_fresh} or plan_items_addr(list)==plan_items_addr(fresh): return false
\tlet span=plan_items_as_slice(slots:, v: list)
\tlet it=plan_items_iter(slots:, v: list)
\tif span.len!={items_len} or it.front!=span.start or it.back!=span.start+span.len: return false
\tif not plan_value_eq(slots:, cells:, a: cells.at(span.start+1), b: plan_value_number({two})): return false
\tif not plan_value_release(edit slots:, cells:, v: list): return false
\tif plan_items_strong_count(slots:, v: list)!={items_count3}: return false
\tif not plan_value_release(edit slots:, cells:, v: list): return false
\treturn not plan_value_retain(edit slots:, v: list)

",
        long = literal(long.as_bytes()),
        str_debug = literal(str_debug.as_bytes()),
        one = 1.0f64.to_bits(),
        two = 2.0f64.to_bits(),
    )
    .unwrap();
}

fn refusal_test(k: &mut String) {
    let v = Value::record(vec![Value::str("a long string past the inline cap"), Value::list(vec![Value::Unit; 3])]);
    let bytes = v.to_bytes();
    let truncated = tag(&Value::from_bytes(&bytes[..bytes.len() - 1]).unwrap_err());
    // The least node and text budgets Rust accepts; one below each refuses.
    let need = (0u64..).find(|&n| Value::from_bytes_bounded(&bytes, (n, usize::MAX)).unwrap().is_some()).unwrap();
    let text = (0usize..).find(|&t| Value::from_bytes_bounded(&bytes, (u64::MAX, t)).unwrap().is_some()).unwrap();
    let nodes = need - 1;
    let none_nodes = Value::from_bytes_bounded(&bytes, (nodes, text)).unwrap().is_none();
    let none_text = Value::from_bytes_bounded(&bytes, (need, text - 1)).unwrap().is_none();
    let fits = Value::from_bytes_bounded(&bytes, (need, text)).unwrap().is_some();
    k.push_str("pub fn test_plan_shared_values_refusal() -> bool:\n\tfacets no_gc, fuel\n");
    store(k);
    let mut n = 0;
    let x = build(&v, k, &mut n);
    write!(
        k,
        "\tlet data={data}
\tvar r=plan_reader_new()
\t// A fresh reader: no error, and its error names no table, row or field.
\tif r.pos!=0 or r.sticky or r.error.tag!=0 or r.error.table!=4294967295 or r.error.row!=4294967295 or r.error.field!=4294967295 or r.error.x!=0 or r.error.y!=0 or r.error.code.tag!=0: return false
\tlet bad=plan_value_from_bytes(edit slots:, edit cells:, edit r:, data: data.take(data.len-1))
\tif plan_value_tag(bad)<8 or r.error.tag!={truncated}: return false
\tvar budget=plan_values_budget(nodes: {nodes}, text: {text})
\tlet short=plan_value_from_bytes_bounded(edit slots:, edit cells:, edit r:, data:, edit budget:)
\tif budget.exhausted!={none_nodes} or (plan_value_tag(short)<8)=={none_nodes}: return false
\tvar budget2=plan_values_budget(nodes: {need}, text: {text_less})
\tlet thin=plan_value_from_bytes_bounded(edit slots:, edit cells:, edit r:, data:, edit budget: budget2)
\tif budget2.exhausted!={none_text}: return false
\tvar budget3=plan_values_budget(nodes: {need}, text: {text})
\tlet whole=plan_value_from_bytes_bounded(edit slots:, edit cells:, edit r:, data:, edit budget: budget3)
\tif budget3.exhausted or (plan_value_tag(whole)<8)!={fits} or not plan_value_eq(slots:, cells:, a: whole, b: {x}): return false
\tvar src: Arena[PlanValue]=arena_new(0)
\tif not src.push(plan_value_unit()): return false
\tif plan_value_tag(plan_items_from(edit slots:, edit cells:, src:, start: 0, len: 2, kind: 6, borrow: false))<8: return false
\treturn plan_value_tag(plan_items_from(edit slots:, edit cells:, src:, start: 0, len: 1, kind: 4, borrow: false))>=8

",
        data = literal(&bytes),
        text_less = text - 1,
    )
    .unwrap();
}

fn main() {
    let mut k = String::new();
    k.push_str("// Generated by shared/oracle/value_fixture.rs from Rust's exact_plan.\n");
    k.push_str(
        "fn plan_fixture_same(a: Arena[u8], skip: u32, b: Slice[u8]) -> bool:
\tfacets no_gc, fuel
\tif a.len<skip or a.len-skip!=b.len: return false
\tfor i in 0..<b.len:
\t\tif a.at(skip+i)!=b[i]: return false
\treturn true

",
    );
    wire_test(&mut k);
    holds_test(&mut k);
    refusal_test(&mut k);
    print!("{k}");
}

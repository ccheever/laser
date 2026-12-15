use exact_plan_observe::*;
fn hex(b: &[u8]) -> String {
    if b.is_empty() {
        return ".".into();
    }
    b.iter().map(|v| format!("{v:02x}")).collect()
}
fn main() {
    assert_eq!(wire::width(u32::MAX as usize), Some(u32::MAX));
    assert_eq!(wire::width(u32::MAX as usize + 1), None);
    println!("limits {PERSIST_LIMIT} {OBSERVED_MAX_BYTES} {OBSERVED_MAX_VALUES}");
    more();
    let mut seed = 71u32;
    for s in ["hello\n\"world\"", "", "🚀", "\0\t\r\u{8}\u{c}\\\u{1f}"]
        .into_iter()
        .map(String::from)
        .chain((0..10).map(|_| {
            (0..17)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 25) as u8 as char
                })
                .collect()
        }))
    {
        let mut result = String::new();
        quote_json(&s, &mut result);
        println!("quote {} {}", hex(s.as_bytes()), hex(result.as_bytes()));
    }
}
#[path = "adapter/wire.rs"]
mod wire;
use exact_plan::{builder::PlanBuilder, Plan, TypeKind, TypesId, Value};
fn words(v: &[u32]) -> String {
    hex(&v.iter().flat_map(|i| i.to_le_bytes()).collect::<Vec<_>>())
}
fn more() {
    for s in [
        br#""hello\n\"world\"""#.as_slice(),
        br#""\uD83D\uDE80""#,
        br#""\uDC00""#,
        br#""\u+041""#,
        br#""\u+fff""#,
        br#""\u+Zzz""#,
        b"\x0c\"ok\"\x0c",
        br#"xhello""#,
        b" \"a\" \t",
        b"\"\xff\"",
        b"\"\"x",
        br#""\uD800""#,
        br#""\uD800\uDBFF""#,
        br#""\udbff\udfff""#,
        br#""\q""#,
        b"\"\x00\"",
        br#""\/\\\b\f\r""#,
        br#""\u00gg""#,
        br#""\u12""#,
    ] {
        println!(
            "string {} {}",
            hex(s),
            decode_string(s).map_or("-".into(), |v| hex(v.as_bytes()))
        );
    }
    let mut called = false;
    let large = "a".repeat(OBSERVED_MAX_BYTES + 1);
    let result = decode_observed(&Plan::default(), TypesId(0), &large, |_| called = true);
    println!("admit {} {}", large.len(), called || result.is_some());
    let mut b = PlanBuilder::default();
    let n = b.primitive(TypeKind::Number);
    let mut deep = PlanBuilder::default();
    let mut t = deep.primitive(TypeKind::Number);
    for _ in 0..65 {
        t = deep.list(t);
    }
    deep.slot("nested", t, Default::default());
    let p = deep.plan();
    let columns = wire::Columns::read(p).unwrap();
    assert_eq!(
        state_schema(p).unwrap_err(),
        "state schema exceeds 64 levels; simplify the state type"
    );
    println!(
        "schema {} {} {} {} -",
        words(&columns.types),
        words(&columns.fields),
        words(&columns.slots),
        hex(&columns.names)
    );
    let boundary = "0".to_string() + &" ".repeat(OBSERVED_MAX_BYTES - 1);
    let mut at = 0;
    let ok = decode_observed(b.plan(), n, &boundary, |i| at = i);
    println!(
        "admit {} {}",
        boundary.len(),
        ok.is_some() && at == boundary.len()
    );
    let yes = b.primitive(TypeKind::Bool);
    let plain = b.primitive(TypeKind::String);
    let s = b.string_enum(&["red".to_string(), "blue".to_string()]);
    let opt = b.option(n);
    let list = b.list(opt);
    let bounded = b.list_with_maximum(yes, std::num::NonZeroU32::new(2));
    let single = b.record("Single", &[("enabled", yes)]);
    let rec = b.record("Row", &[("label", s), ("items", list)]);
    b.slot("state", rec, Default::default());
    b.slot("same", rec, Default::default());
    for p in [&Plan::default(), b.plan()] {
        let c = wire::Columns::read(p).unwrap();
        println!(
            "schema {} {} {} {} {}",
            words(&c.types),
            words(&c.fields),
            words(&c.slots),
            hex(&c.names),
            hex(state_schema(p).unwrap().as_bytes())
        );
    }
    let p = b.plan();
    let c = wire::Columns::read(p).unwrap();
    println!(
        "plan {} {} {}",
        words(&c.types),
        words(&c.fields),
        hex(&c.names)
    );
    for (t, input) in [
        (rec, r#"["red",[1,null,-0.25]]"#),
        (rec, r#"["black",[]]"#),
        (single, "[]"),
        (single, "[true]"),
        (single, "[true,false]"),
        (s, r#""re""#),
        (s, r#""redd""#),
        (s, r#""""#),
        (yes, "true  X"),
        (yes, "true"),
        (rec, "[]"),
        (list, "1]"),
        (n, "\x0c1\x0c"),
        (bounded, "[true]"),
        (bounded, "[true,false]"),
        (bounded, "[true,false,true]"),
        (n, r#""-Nan""#),
        (n, r#""NotANumb""#),
        (s, r#""bad""#),
        (plain, r#""open""#),
        (yes, "false"),
        (s, r#""green""#),
        (s, r#""blue""#),
        (opt, "null"),
        (list, "[null,1]"),
        (list, "[1,]"),
        (n, "1.2e3"),
        (n, "+4"),
        (n, "1e999"),
        (n, r#""NaN""#),
        (n, r#""-Infinity""#),
        (n, ".5"),
        (n, "-0"),
        (n, "1."),
        (n, "1e"),
        (n, "-"),
        (n, "01"),
        (n, "1e+2"),
        (n, "-1e-999"),
        (n, "5e-324"),
        (n, "1.7976931348623157e308"),
        (s, r#""r\u0065d""#),
        (rec, r#"["red"]"#),
        (rec, r#"["red",[],0]"#),
        (list, "[]"),
        (list, "[   "),
        (yes, "fal"),
        (opt, "nu"),
    ] {
        for obs in [true, false] {
            let mut at = 0;
            let v = if obs {
                decode_observed(p, t, input, |i| at = i + 1)
            } else {
                decode(p, t, input.as_bytes())
            };
            let (mut rows, mut text) = (vec![], vec![]);
            if let Some(v) = v {
                wire::pack(&v, &mut rows, &mut text).unwrap();
                for r in rows.chunks_exact_mut(3) {
                    if r[0] == 0 && f64::from_bits((r[2] as u64) << 32 | r[1] as u64).is_nan() {
                        r[1] = 0;
                        r[2] = 0x7ff80000;
                    }
                }
            }
            println!(
                "read {} {obs} {} {at} {} {}",
                t.0,
                hex(input.as_bytes()),
                words(&rows),
                hex(&text)
            );
        }
    }
    for v in [
        Value::str("hello\n\"world\""),
        Value::list(vec![]),
        Value::Number(f64::INFINITY),
        Value::Number(f64::NEG_INFINITY),
        Value::Number(f64::NAN),
        Value::record(vec![
            Value::Unit,
            Value::list(vec![Value::Bool(true), Value::Number(-0.25)]),
            Value::Option(None),
        ]),
    ] {
        let (mut rows, mut text, mut out) = (vec![], vec![], String::new());
        wire::pack(&v, &mut rows, &mut text).unwrap();
        encode(&v, &mut out);
        println!(
            "write {} {} {}",
            words(&rows),
            hex(&text),
            hex(out.as_bytes())
        );
    }
}

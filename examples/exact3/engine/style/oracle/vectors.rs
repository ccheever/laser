use exact_core_engine::{Compiled, CoreEngine};
use exact_engine_api::{Answered, Engine, Question};
use exact_style::StyleRead;
use exact_style_api::StyleOrigin;

fn main() {
    more();
    let dir = tempfile::tempdir().unwrap();
    let entry = dir.path().join("app.contract");
    let tests = include_str!("../src/core_tests.rs");
    let app = tests
        .split("r##\"")
        .nth(1)
        .unwrap()
        .split("\"##")
        .next()
        .unwrap();
    std::fs::write(&entry, app).unwrap();
    let compiled = Compiled::new(&entry).unwrap();
    let mut engine = CoreEngine::compiled(&compiled, 1).unwrap();
    engine.open("/").unwrap();
    let Answered::Node(Some(child)) = engine
        .sync(Question::Find {
            test_id: "child".into(),
        })
        .unwrap()
    else {
        panic!()
    };
    assert!(engine.style_trace_from(child, "opacity", &[]).is_err());
    for property in ["opacity", "text_color"] {
        let trace = engine.style_trace(child, property).unwrap();
        for (i, row) in trace.iter().enumerate() {
            let (source, expected) = match row.origin {
                StyleOrigin::Inherited { node, .. } => (node, 1),
                StyleOrigin::Authored { .. } => (row.node, 4),
                _ => unreachable!(),
            };
            println!("pub fn test_es_{property}_{i}() -> bool:\n\treturn es_trace(source: {source}, node: {}, sites: 1, known: true, mapped: true, platform: false)=={expected}",row.node);
        }
    }
}

use exact_kernel_style::StyleId;
use exact_style::{style_property, SelectionTable};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
include!(concat!(env!("K_ABI"), "/fixture.rs"));

fn literal(s: &[u8]) -> String {
    let mut text = String::from("b\"");
    for &c in s {
        if (32..127).contains(&c) && ![34, 92].contains(&c) {
            text.push(c as char)
        } else {
            text.push_str(&format!("\\x{c:02x}"))
        }
    }
    text.push('"');
    text
}
fn more() {
    let mut seed = 123u32;
    let mut words = vec!["opacity", "text_color", "tEST-ID", "opac", "z", "", "#"];
    for _ in 0..6 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        words.push(StyleId::ALL[seed as usize % StyleId::ALL.len()].name());
    }
    for (i, word) in words.into_iter().enumerate() {
        if let Err(reason) = style_property(word) {
            println!("pub fn test_es_word_error_{i}() -> bool:\n\treturn es_word_error(s: {}, expected: {})",literal(word.as_bytes()),literal(reason.as_bytes()));
        }
        let mut near = [0; 3];
        let id = match style_property(word) {
            Ok(id) => id as u32,
            Err(msg) if msg.contains("is a property") => 256,
            Err(msg) => {
                for (j, w) in msg
                    .split("near names: ")
                    .nth(1)
                    .unwrap()
                    .split(", ")
                    .enumerate()
                {
                    near[j] = style_property(w).unwrap() as u32;
                }
                257
            }
        };
        println!("pub fn test_es_property_{i}() -> bool:\n\treturn es_name(s: {}, id: {id}, a: {}, b: {}, c: {})",literal(word.as_bytes()),near[0],near[1],near[2]);
    }

    let (mut bytes, plan, key) = encoded(8, 0);
    let start = 40 + u32::from_le_bytes(bytes[36..40].try_into().unwrap()) as usize;
    let payload: Value = serde_json::from_slice(&bytes[start..bytes.len() - 32]).unwrap();
    let row = payload["omitted"][key.to_string()].clone();
    let original = SelectionTable::read(&bytes, &plan).unwrap();
    for (i, raw) in [
        "1e9999",
        "1e309",
        "-1e400",
        "1e308",
        "1e-400",
        "-0",
        "18446744073709551616",
        "0e9999",
        "0.5e400",
        "9e999",
        "9.5",
        "-0.1e309",
        r#""\ud800""#,
        r#""\udc00x""#,
        r#""\ud83d\ude00""#,
        r#"{"\ud800":1}"#,
        r#"{"\ud83d\ude00":1}"#,
        r#""\u+041""#,
        r#"{"\u+041":1}"#,
        r#""\ud800\u+c00""#,
    ]
    .iter()
    .map(|s| s.to_string())
    .chain((125..128).map(|n| "[".repeat(n) + &"]".repeat(n)))
    .chain((125..128).map(|n| r#"{"a":"#.repeat(n) + "1" + &"}".repeat(n)))
    .collect::<Vec<_>>()
    .iter()
    .enumerate()
    {
        for (j, input) in [
            format!(r#"{{"rows":{{"1":{raw}}}}}"#),
            format!(r#"{{"x":{raw}}}"#),
        ]
        .iter()
        .enumerate()
        {
            bytes.truncate(start);
            bytes.extend_from_slice(input.as_bytes());
            bytes.extend_from_slice(&Sha256::digest(&bytes));
            let read = SelectionTable::read(&bytes, &plan);
            match &read {
                Err(e) => assert_eq!(
                    e,
                    "development sites: corrupt table; rebuild the development bundle"
                ),
                Ok(t) if j == 0 => assert_eq!(
                    t.selection(1),
                    Some(&serde_json::from_str::<Value>(raw).unwrap())
                ),
                _ => (),
            }
            // Loans grow with the input so only the reader's rules can refuse.
            let room = (input.len() + 64).max(320);
            println!("pub fn test_es_number_{i}_{j}() -> bool:\n\tvar b: FixedArray[u8, {room}]=fixed_new()\n\tvar t: FixedArray[u32, {}]=fixed_new()\n\treturn (es_parse(s: {}, edit buf: b.as_mut_slice(), edit t: t.as_mut_slice())!=0)=={}",4 * room,literal(input.as_bytes()),read.is_ok());
        }
    }
    let mut cases = vec![
        (
            1,
            r#"{"omitted":{"1":{"refused":123},"1":{"refused":"ok"}}}"#.to_string(),
        ),
        (1, r#"{"omitted":{"1":{"alias":123,"zzz":1}}}"#.into()),
        (1, r#"{"omitted":{"1":{"zzz":1,"aaa":2}}}"#.into()),
        (1, r#"{"omitted":{"1":{"token":123}}}"#.into()),
        (
            356,
            r#"{"omitted":{"356":{"token":1,"declaration":true}}}"#.into(),
        ),
        (1, r#"{"omitted":{"x":{},"1":{"refused":false}}}"#.into()),
        (1, r#"{"omitted":{"1":{"refused":false},"!":{}}}"#.into()),
        (
            1,
            r#"{"omitted":{"1":{"token":false,"token":"a","dial":null}}}"#.into(),
        ),
    ];
    let mut v = row.clone();
    v["applying"]["file"] = json!(123);
    v["applying"]["col"] = json!(true);
    cases.push((1, json!({"omitted":{"1":v}}).to_string()));
    for token in [
        "18446744073709551616",
        r#""\b""#,
        "-0",
        "0e0",
        "-2.5e10",
        "1e-8",
        r#""\u0000\u001f\f\t\n""#,
    ] {
        let mut v = row.clone();
        v["applying"]["start"] = json!("INSERT");
        cases.push((
            7,
            json!({"omitted":{"7":v}})
                .to_string()
                .replace("\"INSERT\"", token),
        ));
    }
    // Map ranges report the first missing field in declaration order and
    // accept u32::MAX. Array ranges check positions in declaration order.
    let full = json!({"file":"f","start":0,"end":1,"line":1,"col":1,"end_line":1,"end_col":2});
    for (drop, start) in [
        (&["col", "end_col"][..], json!(0)),
        (&["start", "file"][..], json!(0)),
        (&["line"][..], json!(4294967295u64)),
        (&["line"][..], json!(4294967296u64)),
    ] {
        let mut applying = full.clone();
        applying["start"] = start;
        for name in drop {
            applying.as_object_mut().unwrap().remove(*name);
        }
        let mut v = row.clone();
        v["applying"] = applying;
        cases.push((7, json!({"omitted":{"7":v}}).to_string()));
    }
    let mut v = row.clone();
    v["applying"] = json!(["f", 4294967295u64, 1, 1, 1, 1, true]);
    cases.push((7, json!({"omitted":{"7":v}}).to_string()));
    for (i, (key, input)) in cases.iter().enumerate() {
        bytes.truncate(start);
        bytes.extend_from_slice(input.as_bytes());
        bytes.extend_from_slice(&Sha256::digest(&bytes));
        let reason = SelectionTable::read(&bytes, &plan)
            .and_then(|t| t.omitted(*key))
            .unwrap_err();
        println!("pub fn test_es_competing_{i}() -> bool:\n\treturn es_record_error(s: {}, key: {key}, expected: {})",literal(input.as_bytes()),literal(reason.as_bytes()));
    }
    for (i, program) in [
        "[256]",
        "[-1]",
        r#""abc""#,
        "null",
        "[1.0]",
        "[1,2,true]",
        "[{}]",
        "[-0]",
        "[1,2,3,[]]",
    ]
    .iter()
    .enumerate()
    {
        let input = format!(r#"{{"program":{program}}}"#);
        bytes.truncate(start);
        bytes.extend_from_slice(input.as_bytes());
        bytes.extend_from_slice(&Sha256::digest(&bytes));
        let reason = SelectionTable::read(&bytes, &plan)
            .unwrap()
            .selection_program()
            .err()
            .unwrap();
        println!("pub fn test_es_program_error_{i}() -> bool:\n\treturn es_program_reason(s: {}, expected: {})",literal(input.as_bytes()),literal(reason.as_bytes()));
    }
    for n in [39, 40, 43] {
        let mut wire = b"XST\x02".to_vec();
        wire.resize(n, 0);
        if n > 40 {
            wire[36] = 3;
            wire[40..].copy_from_slice(b"abc");
        }
        wire.extend_from_slice(&Sha256::digest(&wire));
        println!("pub fn test_es_install_{n}() -> bool:\n\tvar dst: FixedArray[u8, 71]=fixed_new()\n\tlet p=es_install(s: {}, edit catalogue: dst.as_mut_slice())",literal(&wire));
        if n == 39 {
            println!("\treturn p==0");
            continue;
        }
        let mut old = wire[..36].to_vec();
        old[3] = 1;
        old.extend_from_slice(&wire[40..n]);
        old.extend_from_slice(&Sha256::digest(&old));
        println!(
            "\treturn p=={n} and base_compare(a: dst.as_slice().take({}), b: {})==0",
            old.len(),
            literal(&old)
        );
    }
    for gap in 0..=3 {
        let mut visits = usize::MAX - gap;
        let call = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            original.omitted_counted(key, &mut visits).unwrap().unwrap();
        }));
        assert_eq!(call.is_err(), cfg!(debug_assertions) && gap < 3);
        assert_eq!(
            visits,
            match (gap, call.is_err()) {
                (0, true) => usize::MAX,
                (_, true) => usize::MAX - gap + 1,
                _ => (usize::MAX - gap).wrapping_add(3),
            }
        );
    }
    bytes.truncate(start);
    bytes.extend_from_slice(br#"{"rows":{"7":{"id":1}},"tokens":{"3":{"candidates":[],"tuples":[[{"winner":0,"links":[]},{"winner":1,"links":[]}]]}}}"#);
    bytes.extend_from_slice(&Sha256::digest(&bytes));
    let table = SelectionTable::read(&bytes, &plan).unwrap();
    assert_eq!(table.selection(7), Some(&json!({"id":1})));
    assert!(table.selection(0).is_none() && table.selection_program().unwrap().is_none());
    for dark in [false, true] {
        assert_eq!(
            table.token_selection(3, 0, dark),
            Some(json!({"candidates":[],"winner":u8::from(dark),"links":[]}))
        );
    }
    assert!(table.token_selection(3, usize::MAX, false).is_none());
    for (i, change) in [
        "ok",
        "alias",
        "owner",
        "colour",
        "kind",
        "value",
        "token",
        "dial",
        "empty",
        "range",
        "refused",
        "bad",
        "key",
        "table",
        "refusal",
        "null",
        "miss",
        "-token",
        "-applying",
        "-dial",
        "-declaration",
        "-kind",
        "-value",
        "alias-null",
        "alias-string",
        "alias-bool",
        "alias-int",
        "alias-short",
        "alias-long",
        "file-bool",
        "end-high",
        "start-neg",
        "end-string",
        "end-map",
        "end-seq",
        "end-null",
        "no-start",
        "no-end",
        "no-file",
        "no-line",
        "no-col",
        "no-end_line",
        "no-end_col",
        "token-map",
        "token-int",
        "token-null",
        "kind-type",
        "bad-list",
        "short-struct",
        "extra-struct",
        "bad-number",
        "bad-string",
    ]
    .into_iter()
    .enumerate()
    {
        let mut v = row.clone();
        match change {
            "alias-null" => v["alias"] = Value::Null,
            "alias-string" => v["alias"] = json!("bad"),
            "alias-bool" => v["alias"] = json!(false),
            "alias-int" => v["alias"] = json!(4),
            "alias-short" => v["alias"] = json!(["f", 1]),
            "alias-long" => v["alias"] = json!(["f", 1, 2, 3, 4, 5, 6, 7]),
            "file-bool" => v["alias"]["file"] = json!(true),
            "end-high" => v["alias"]["end"] = json!(4294967296u64),
            "start-neg" => v["alias"]["start"] = json!(-2),
            "end-string" => v["alias"]["end"] = json!("x"),
            "end-map" => v["alias"]["end"] = json!({}),
            "end-seq" => v["alias"]["end"] = json!([]),
            "end-null" => v["alias"]["end"] = Value::Null,
            s if s.starts_with("no-") => {
                v["alias"].as_object_mut().unwrap().remove(&s[3..]);
            }
            "token-map" => v["token"] = json!({}),
            "token-int" => v["token"] = json!(42),
            "token-null" => v["token"] = Value::Null,
            "kind-type" => v["kind"] = json!([]),
            "bad-list" => v = json!([]),
            "short-struct" => v = json!(["x"]),
            "extra-struct" => {
                v = json!([
                    "x",
                    v["applying"],
                    v["alias"],
                    "d",
                    v["declaration"],
                    "color",
                    "inherit",
                    1
                ])
            }
            "bad-number" => v = json!(123),
            "bad-string" => v = json!("bad"),
            "alias" => {
                v.as_object_mut().unwrap().remove("alias");
            }
            name if name.starts_with('-') => {
                v.as_object_mut().unwrap().remove(&name[1..]);
            }
            "owner" | "colour" | "kind" | "value" => v[change] = json!("platform"),
            "token" | "dial" => v[change] = json!(""),
            "empty" => v["alias"]["file"] = json!(""),
            "range" => v["applying"]["end"] = json!(0),
            "refused" => v = json!({"refused":"refused"}),
            "bad" => v = Value::Null,
            "refusal" => v = json!({"refused":0}),
            _ => (),
        }
        let value = match change {
            "key" => json!({"omitted":{"-1":v}}),
            "table" => json!({"omitted":false}),
            "null" => Value::Null,
            "miss" => json!({}),
            _ => json!({"omitted":{key.to_string():v}}),
        };
        bytes.truncate(start);
        let input = serde_json::to_vec(&value).unwrap();
        bytes.extend_from_slice(&input);
        bytes.extend_from_slice(&Sha256::digest(&bytes));
        let mut visits = 0;
        let result = SelectionTable::read(&bytes, &plan).and_then(|t| t.omitted(key));
        if let Err(reason) = result {
            println!("pub fn test_es_diagnostic_{i}() -> bool:\n\treturn es_record_error(s: {}, key: {key}, expected: {})",literal(&input),literal(reason.as_bytes()));
        }
        let status = match SelectionTable::read(&bytes, &plan) {
            Err(e) if e.starts_with("invalid selection") => 11,
            Err(e) if e.starts_with("invalid omitted table") => 12,
            Err(e) if e.starts_with("invalid omitted key") => 13,
            Err(e) if e.starts_with("invalid omitted refusal") => 14,
            Err(e) => panic!("{e}"),
            Ok(table) => match table.omitted_counted(key, &mut visits) {
                Ok(Some(_)) => 0,
                Ok(None) => 6,
                Err(e) if e == "refused" => 1,
                Err(e) if e.contains("missing field `alias`") => 3,
                Err(e) if e.contains("unknown field") => 20,
                Err(e) if e.contains("missing field") && !change.starts_with("no-") => {
                    let fields = ["token", "applying", "dial", "declaration", "kind", "value"];
                    4 + fields
                        .iter()
                        .position(|name| e.contains(&format!("missing field `{name}`")))
                        .unwrap()
                }
                Err(_) => 2,
            },
        };
        println!("pub fn test_es_omit_{i}() -> bool:\n\treturn es_record(s: {}, key: {key}, expect: {status}, visits: {visits})",literal(&input));
    }
    for (i, (a, b)) in [("1", "01"), ("01", "1"), ("+1", "01"), ("1", "1")]
        .into_iter()
        .enumerate()
    {
        let input =
            format!(r#"{{"omitted":{{"{a}":{{"refused":"first"}},"{b}":{{"refused":"last"}}}}}}"#);
        bytes.truncate(start);
        bytes.extend_from_slice(input.as_bytes());
        bytes.extend_from_slice(&Sha256::digest(&bytes));
        let reason = SelectionTable::read(&bytes, &plan)
            .unwrap()
            .omitted(1)
            .unwrap_err();
        println!("pub fn test_es_alias_{i}() -> bool:\n\treturn es_record_error(s: {}, key: 1, expected: {})",literal(input.as_bytes()),literal(reason.as_bytes()));
    }
    let mut wire = b"XST\x02".to_vec();
    wire.extend_from_slice(&[0; 36]);
    wire.extend_from_slice(b"{}");
    wire.extend_from_slice(&Sha256::digest(&wire));
    for i in 0..4 {
        let mut v = wire.clone();
        match i {
            1 => v[40] ^= 1,
            2 => v.truncate(71),
            3 => {
                v[36] = 3;
                v.truncate(42);
                v.extend_from_slice(&Sha256::digest(&v))
            }
            _ => (),
        }
        let err = SelectionTable::read(&v, &plan).err().unwrap();
        let offset = if err.contains("corrupt table") { 0 } else { 40 };
        println!("pub fn test_es_wire_{i}() -> bool:\n\tvar dst: FixedArray[u8, 80]=fixed_new()\n\treturn es_install(s: {}, edit catalogue: dst.as_mut_slice())=={offset}",literal(&v));
    }
}

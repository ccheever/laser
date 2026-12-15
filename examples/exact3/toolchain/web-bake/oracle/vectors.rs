use exact_plan::Value;
use exact_web_bake::{Module, Work, MAX_MEMORY_BYTES, MAX_VALUE_BYTES};
use std::{env, fs};

fn main() {
    if env::args().nth(2).as_deref() == Some("refusal") {
        return refusals();
    }
    let tests = fs::read_to_string(env::args().nth(1).unwrap()).unwrap();
    let reply = tests
        .split_once("const REPLY: &str = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    if env::args().nth(2).as_deref() == Some("vm") {
        return module_cases(&tests, reply);
    }
    let clean = wat::parse_str(reply.replace("BODY", "i64.const 8589934592")).unwrap();
    println!("pub fn test_wb_limits() -> bool:\n\treturn wb_limit(0)=={MAX_VALUE_BYTES} and wb_limit(1)=={MAX_MEMORY_BYTES}");
    let sizes = tests
        .split_once("for tuples in [")
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0;
    let mut seed = 351u32;
    let mut values = sizes
        .split(", ")
        .map(|s| s.parse::<u32>().unwrap())
        .collect::<Vec<_>>();
    values.push(0);
    for _ in 0..8 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        values.push(seed % 33);
    }
    for (i, n) in values.into_iter().enumerate() {
        let work = Work::default();
        work.built();
        let module = Module::compile(&clean, &work).unwrap();
        let mut batch = module.batch(&work);
        for j in 0..n {
            let req =
                Value::record(vec![Value::str(&j.to_string()), Value::list(vec![])]).to_bytes();
            batch.evaluate(&req).unwrap();
        }
        batch.finish().unwrap();
        let [b, m, o] = work.counts();
        println!("pub fn test_wb_work_{i}() -> bool:\n\treturn wb_replay_work(n: {n}, builds: {b}, modules: {m}, opens: {o})");
    }
}

fn bytes(b: &[u8]) -> String {
    let mut s = String::from("b\"");
    for x in b {
        s += &format!("\\x{x:02x}");
    }
    s.push('"');
    s
}
fn refusals() {
    use exact_web_bake::Refusal;
    for (i, (id, detail, name)) in [
        ("web.rust-bake-imports", "Imports host.clock", None),
        (
            "web.rust-bake-reply",
            "Expected exactly one plan value: TrailingBytes(1)",
            Some("countLetters"),
        ),
        ("", "", Some("")),
        (
            "a\n\t\"\\\0",
            "\u{8}\u{c}\r\u{1f}❤⚡\u{1f944}",
            Some("q\u{301}"),
        ),
        ("漢字", "\u{7f}\u{feff}🙂\u{10ffff}", Some("\0\\\n")),
    ]
    .into_iter()
    .enumerate()
    {
        let mut r = Refusal::new(id, detail);
        if let Some(n) = name {
            r = r.at("old").at(n);
        }
        let line = exact_static_web::RustBakeRefusal {
            id: id.into(),
            detail: detail.into(),
            source: r.source.clone(),
        };
        for (mode, expected) in [
            serde_json::to_string(&r).unwrap(),
            format!("{r:?}"),
            serde_json::to_string(&line).unwrap(),
        ]
        .into_iter()
        .enumerate()
        {
            println!("pub fn test_wb_refusal_{i}_{mode}() -> bool:\n\treturn wb_expected(id: {}, detail: {}, source: {}, present: {}, mode: {mode}, expected: {})",bytes(id.as_bytes()),bytes(detail.as_bytes()),bytes(name.unwrap_or_default().as_bytes()),name.is_some(),bytes(expected.as_bytes()));
        }
    }
}

fn module_cases(tests: &str, reply: &str) {
    let mut serial = 0;
    let mut case = |wat: &str, input: Option<&[u8]>| {
        let wasm = wat::parse_str(wat).unwrap();
        let w = Work::default();
        let mut answer = Vec::new();
        let result = Module::compile(&wasm, &w).and_then(|m| {
            if let Some(bytes) = input {
                let mut batch = m.batch(&w);
                answer = batch.evaluate(bytes)?;
                batch.finish()?;
            }
            Ok(())
        });
        let (id, detail, name) = result
            .err()
            .map(|r| (r.id, r.detail, r.source.unwrap_or_default()))
            .unwrap_or_default();
        println!("pub fn test_wb_module_{serial}() -> bool:\n\treturn wb_case(wasm: {}, input: {}, expected: {}, id: {}, detail: {}, source: {}, execute: {})",
            bytes(&wasm),bytes(input.unwrap_or_default()),bytes(&answer),bytes(id.as_bytes()),bytes(detail.as_bytes()),bytes(name.as_bytes()),input.is_some());
        serial += 1;
    };
    for line in tests.split("const REPLY").next().unwrap().lines() {
        if let Some((_, part)) = line.split_once("\"(module ") {
            let wat = part
                .split("\"#")
                .next()
                .unwrap()
                .split("\",")
                .next()
                .unwrap();
            case(&format!("(module {wat}"), None);
        }
    }
    for wat in [
        "(module)",
        "(module (memory 0 0))",
        "(module (memory 1 1) (func (result i32 i64) i32.const 1 i64.const 2))",
        "(module (memory 1024 1024))",
        "(module (memory 1 1 shared))",
        "(module (memory i64 1 2))",
        "(module (memory 1 1)(memory 1 1))",
        "(module (memory 1 1)(table 0 1048576 funcref))",
        "(module (memory 1 1)(table 0 1048576 funcref)(table 0 1 funcref))",
        r#"(module (import "a\00b" "x\00" (func)))"#,
        "(module (import \"a\" \"x\" (func))(import \"b\" \"y\" (memory 1)))",
    ] {
        case(wat, None);
    }
    let name = tests
        .split_once("let request = call(\"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    let req = Value::record(vec![Value::str(name), Value::list(vec![])]).to_bytes();
    let clean = reply.replace("BODY", "i64.const 8589934592");
    case(&clean, Some(&req));
    let trap_open = clean.replace(
        r#"(export "open") (result i32) i32.const 0"#,
        r#"(export "open") (result i32) unreachable"#,
    );
    assert_ne!(trap_open, clean);
    case(&trap_open, Some(&req));
    for body in tests
        .split_once("for (body, id)")
        .unwrap()
        .1
        .split_once("] {")
        .unwrap()
        .0
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|t| !t.starts_with("web."))
    {
        case(&reply.replace("BODY", body), Some(&req));
    }
    for body in [
        "i64.const 65537",
        "i64.const 72057598332895232",
        "unreachable",
        "i64.const 4294967296",
        "i32.const 1 i32.const 1 i32.store8 i64.const 8589934592",
    ] {
        case(&reply.replace("BODY", body), Some(&req));
    }
    case(&clean.replace("(export \"memory\")", ""), Some(&req));
    for body in [
        "i32.const 1 i32.const 2 i32.const 7 i32.const 0 select i32.store8 i64.const 8589934592",
        "block nop end i32.const 1 i32.const 0 i32.const 1 memory.copy i64.const 8589934592",
        "i32.const 1 i32.const 11 i32.const 2 i32.div_s i32.store8 i64.const 8589934592",
        "i32.const 1 i32.const 257 i32.const 3 i32.rotl i32.store8 i64.const 8589934592",
        "i32.const 1 i32.const 8 i32.clz i32.store8 i64.const 8589934592",
        "i32.const 1 i32.const 9 i32.popcnt i32.store8 i64.const 8589934592",
        "i32.const 1 i64.const 7 i64.clz i64.store8 i64.const 8589934592",
        "i32.const 1 i32.const 65535 i32.extend16_s i32.const 20 i32.shr_u i32.store8 i64.const 8589934592",
    ] {case(&reply.replace("BODY",body),Some(&req));}
    let indirect=reply.replace("(table 1 1 funcref)", "(type $t (func (result i64))) (table 1 1 funcref) (elem (i32.const 0) $f) (func $f (type $t) i64.const 8589934592)").replace("BODY","i32.const 0 call_indirect (type $t)");
    case(&indirect, Some(&req));
    let pair = reply
        .replace(
            "(table 1 1 funcref)",
            "(table 1 1 funcref) (func $pair (result i32 i64) (local i32) i32.const 1 i64.const 1)",
        )
        .replace("BODY", "call $pair i64.store8 i64.const 8589934592");
    case(&pair, Some(&req));
    // Fuel boundaries: the stock crate finds the smallest spin count that
    // runs out of fuel; both sides become vectors, so translation, operator
    // and bulk fuel must match wasmi exactly.
    let spin = "(func $spin (param i32) (loop $l local.get 0 i32.const 1 i32.sub local.tee 0 br_if $l))";
    let pad = format!("(func $pad (param i32) (result i32) local.get 0{})", " nop".repeat(300));
    let fill = "i32.const 8192 i32.const 0 i32.const 32768 memory.fill";
    let rec = "(func $deep (param i32) (result i32) local.get 0 i32.eqz if (result i32) i32.const 0 else local.get 0 i32.const 1 i32.sub call $deep end)";
    let templates = [
        (spin.to_string(), "i32.const N call $spin".to_string()),
        (format!("{spin} {pad}"), "i32.const N call $spin i32.const 0 call $pad drop".to_string()),
        (format!("{spin} {pad}"), "i32.const 0 call $pad drop i32.const N call $spin".to_string()),
        (spin.to_string(), format!("i32.const N call $spin {fill}")),
        (format!("{spin} {rec}"), "i32.const N call $spin i32.const 990 call $deep drop".to_string()),
        (spin.to_string(), "i32.const 0 i32.const 0 call $free i32.const N call $spin".to_string()),
        (format!("{spin} {pad}"), format!("i32.const 0 i32.const 0 call $free i32.const 0 call $pad drop i32.const N call $spin {fill}")),
        (rec.to_string(), "i32.const 0 i32.const 0 call $free i32.const N call $deep drop".to_string()),
    ];
    for (items, body) in templates {
        let make = |n: u32| {
            reply
                .replace("(table 1 1 funcref)", &format!("(table 1 1 funcref) {items}"))
                .replace("(func (export \"free\")", "(func $free (export \"free\")")
                .replace("BODY", &format!("{} i64.const 8589934592", body.replace("N", &n.to_string())))
        };
        let passes = |n: u32| {
            let wasm = wat::parse_str(make(n)).unwrap();
            let w = Work::default();
            let m = Module::compile(&wasm, &w).ok().unwrap();
            let mut batch = m.batch(&w);
            let r = batch.evaluate(&req).and_then(|_| batch.finish());
            if std::env::var("WB_DEBUG").is_ok() { eprintln!("{n} {:?}", r.as_ref().err()); }
            r.is_ok()
        };
        let (mut lo, mut hi) = (1u32, 10_000_000u32);
        assert!(passes(lo) && !passes(hi));
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if passes(mid) { lo = mid } else { hi = mid }
        }
        case(&make(lo), Some(&req));
        case(&make(hi), Some(&req));
    }
    for b in [
        vec![],
        vec![0],
        vec![1, 0],
        vec![1, 0, 0],
        vec![255],
        vec![5; 66],
        vec![2, 1, 0, 0, 0, 0xff],
        vec![6, 7, 0, 0, 0],
        vec![7, 0, 0, 0, 0],
        vec![7, 2, 0, 0, 0, 3, 6, 0, 0, 0, 0],
        vec![0, 0, 0, 0, 0, 0, 0, 0xf0, 0x7f],
    ] {
        case(&clean, Some(&b));
    }
}

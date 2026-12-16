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
    if env::args().nth(2).as_deref() == Some("nan") {
        return nan_cases(&tests, reply);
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
        // "raw:" and hex digits give the bytes of a module directly.
        let wasm = match wat.strip_prefix("raw:") {
            Some(hex) => (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect(),
            None => wat::parse_str(wat).unwrap(),
        };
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
    // global.get in constant expressions: a defined global and an unknown
    // index (kmutate found these untested). Admission refuses imports
    // before validation, so an imported global cannot be reached.
    for wat in [
        "(module (memory 1 1) (global i32 (i32.const 1)) (global i32 (global.get 0)))",
        "(module (memory 1 1) (global i32 (global.get 3)))",
        "(module (memory 1 1) (global (mut i32) (i32.const 1)) (global i32 (global.get 0)))",
    ] {
        case(wat, None);
    }
    // br_on_cast flags: 3 (both nullable) is the largest valid value.
    // No reference type before it, so the reader meets the flags first.
    let cast = wat::parse_str("(module (memory 1 1) (func unreachable br_on_cast 0 anyref anyref unreachable))").unwrap();
    let at = cast.windows(3).position(|w| w == [0xfb, 0x18, 0x03]).unwrap();
    for flags in [3u8, 4] {
        let mut m = cast.clone();
        m[at + 2] = flags;
        let hex: String = m.iter().map(|b| format!("{b:02x}")).collect();
        case(&format!("raw:{hex}"), None);
    }
    // Shared-everything atomics 0xfe 0x4f..0x71: 0x5c..0x66 read a second
    // index. Each body ends after one index, so only those meet the end
    // of the body while reading (kmutate found the boundary untested).
    for code in [0x5bu8, 0x5c, 0x66, 0x67] {
        let body = [0x00, 0xfe, code, 0x00, 0x00];
        let mut m = b"\0asm\x01\0\0\0\x01\x04\x01\x60\x00\x00\x03\x02\x01\x00\x05\x04\x01\x01\x01\x01\x0a".to_vec();
        m.extend_from_slice(&[body.len() as u8 + 2, 1, body.len() as u8]);
        m.extend_from_slice(&body);
        let hex: String = m.iter().map(|b| format!("{b:02x}")).collect();
        case(&format!("raw:{hex}"), None);
    }
    // An element segment whose type is not the table's.
    case("(module (memory 1 1) (table 1 1 externref) (func) (elem (table 0) (i32.const 0) funcref (ref.func 0)))", None);
    // A five-byte i32.const: its upper bits must not reach a 64-bit use.
    case(&reply.replace("BODY", "i32.const 1 i32.const -2147483648 i64.extend_i32_u i64.const 32 i64.shr_u i32.wrap_i64 i32.store8 i64.const 8589934592"), Some(&req));
}

// Which NaN wasmi returns when both operands of a float operator are NaN,
// for every operator and for each way its translator can receive the
// operands: two registers, a fold of two constants, or a constant on the
// left or the right. The reply byte is 1 when the result is the left
// operand quieted, 2 for the right one, 0 otherwise. These bits are a
// property of the host (WORKAROUNDS R4): the check replays them on
// x86-64 only.
fn nan_cases(tests: &str, reply: &str) {
    let name = tests.split_once("let request = call(\"").unwrap().1.split_once('"').unwrap().0;
    let req = Value::record(vec![Value::str(name), Value::list(vec![])]).to_bytes();
    let mut serial = 0;
    for (t, i, a, b, qa, qb) in [
        ("f32", "i32", "0x7fa00001", "0xff800002", "0x7fe00001", "0xffc00002"),
        ("f64", "i64", "0x7ff4000000000001", "0xfff0000000000002", "0x7ffc000000000001", "0xfff8000000000002"),
    ] {
        let na = format!("{i}.const {a} f{}.reinterpret_{i}", &t[1..]);
        let nb = format!("{i}.const {b} f{}.reinterpret_{i}", &t[1..]);
        for op in ["add", "sub", "mul", "div", "min", "max"] {
            let helpers = format!(
                "(func $cls (param {i}) (result i32) local.get 0 {i}.const {qa} {i}.eq local.get 0 {i}.const {qb} {i}.eq i32.const 2 i32.mul i32.add) \
                 (func $r (param {t} {t}) (result {t}) local.get 0 local.get 1 {t}.{op}) \
                 (func $l (param {t}) (result {t}) {t}.const nan:{} local.get 0 {t}.{op}) \
                 (func $k (param {t}) (result {t}) local.get 0 {t}.const -nan:{} {t}.{op})",
                if t == "f32" { "0x200001" } else { "0x4000000000001" },
                if t == "f32" { "0x2" } else { "0x2" },
            );
            for body in [
                format!("{na} {nb} call $r"),
                format!("{t}.const nan:{} {t}.const -nan:0x2 {t}.{op}", if t == "f32" { "0x200001" } else { "0x4000000000001" }),
                format!("{nb} call $l"),
                format!("{na} call $k"),
            ] {
                let wat = reply
                    .replace("(table 1 1 funcref)", &format!("(table 1 1 funcref) {helpers}"))
                    .replace("BODY", &format!("i32.const 1 {body} {i}.reinterpret_{t} call $cls i32.store8 i64.const 8589934592"));
                let wasm = wat::parse_str(&wat).unwrap();
                let w = Work::default();
                let m = Module::compile(&wasm, &w).unwrap();
                let mut batch = m.batch(&w);
                let (answer, id, detail) = match batch.evaluate(&req).and_then(|a| batch.finish().map(|_| a)) {
                    Ok(a) => (a, String::new(), String::new()),
                    Err(r) => (Vec::new(), r.id.to_string(), r.detail),
                };
                println!("pub fn test_wb_nan_{serial}() -> bool:\n\treturn wb_case(wasm: {}, input: {}, expected: {}, id: {}, detail: {}, source: {}, execute: true)",
                    bytes(&wasm), bytes(&req), bytes(&answer), bytes(id.as_bytes()), bytes(detail.as_bytes()), bytes(b""));
                serial += 1;
            }
        }
    }
}

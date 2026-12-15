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

use exact_plan::Value;
use exact_web_bake::{Module, Work, MAX_MEMORY_BYTES, MAX_VALUE_BYTES};
use std::{env, fs};

fn main() {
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

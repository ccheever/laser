use contract::CompileError;
use exact_plan::Plan;
use serde_json::{Value, json};
use std::io::Write;

fn record(src: &str, answer: Value) {
    let raw: Vec<u32> = contract_syntax::lex_raw::scan_raw(src)
        .iter()
        .flat_map(|t| [t.kind as u32, t.start, t.end, t.line, t.col])
        .collect();
    let row = json!({"test": std::thread::current().name(), "src": src,
                     "raw": raw, "answer": answer});
    let mut dst = std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var_os("CAPTURE").unwrap()).unwrap();
    writeln!(dst, "{row}").unwrap();
}

pub fn compile(src: &str) -> Result<Plan, CompileError> {
    let result = contract::compile(src);
    record(src, match &result {
        Ok(plan) => json!({"plan": plan.encode()}),
        Err(e) => json!({"error": e.to_json()}),
    });
    result
}

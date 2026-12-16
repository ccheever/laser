mod deep;
use exact_cli::{schema, table};
use std::fs;
fn main() {
    let mut input = String::new();
    let mut output = String::new();
    for op in table::OPERATIONS {
        input.push_str(&format!("{}\n", schema::input(op)));
        output.push_str(&format!("{}\n", schema::output(op)));
    }
    fs::write("input.jsonl", input).unwrap();
    fs::write("output.jsonl", output).unwrap();
    let extra: Vec<_> = deep::limits().iter().map(|op| {
        (op.output, op.refused, schema::output(op).to_string())
    }).collect();
    fs::write("deep.json", serde_json::to_vec(&extra).unwrap()).unwrap();
    fs::write("record.json", exact_diag::RECORD_SCHEMA).unwrap();
}

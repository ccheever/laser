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
    fs::write("record.json", exact_diag::RECORD_SCHEMA).unwrap();
}

//! Supplement the shared oracle with formatter inputs from the integration tests.
use std::fmt::Write;

mod commands;
mod diff;
include!("cases.rs");

fn hex(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    let mut result = String::with_capacity(s.len() * 2);
    for byte in s {
        write!(result, "{byte:02x}").unwrap();
    }
    result
}

fn formatted(name: &str, input: &str) -> Result<String, contract_syntax::SyntaxError> {
    let after = contract_syntax::fmt::format(input)?;
    let answer = diff::unified(name, input, &after);
    println!(
        "diff\t{}\t{}\t{}\t{}",
        hex(name.as_bytes()),
        hex(input.as_bytes()),
        hex(after.as_bytes()),
        hex(answer.as_bytes())
    );
    Ok(after)
}

fn main() {
    fmt::harvest_cases();
    unsaved::harvest_cases();
}

// The scratch test modules call these two taps with the original input.
use contract_syntax::{File, SyntaxError};
use std::io::Write;

fn tap(source: &str) {
    let line = serde_json::to_string(&(std::thread::current().name(), source)).unwrap();
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("inputs")
        .unwrap();
    writeln!(file, "{line}").unwrap();
}

fn parse(source: &str) -> Result<File, SyntaxError> {
    tap(source);
    contract_syntax::parse(source)
}

fn format(source: &str) -> Result<String, SyntaxError> {
    tap(source);
    contract_syntax::fmt::format(source)
}

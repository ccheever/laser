// The scratch test modules call these two taps with the original input.
use contract_syntax::{File, SyntaxError};
use std::io::Write;

// This same projection runs in the hosted test over the K dependencies.
// Include complete action bodies and expansion diagnostics, including spans.
fn syntax_answer(source: &str, format: bool) -> String {
    if format {
        return format!("{:?}", contract_syntax::fmt::format(source));
    }
    match contract_syntax::parse(source) {
        Err(error) => format!("{error:?}"),
        Ok(file) => {
            let (expanded, errors) = contract_syntax::inline::calls::expand_file(&file);
            let actions: Vec<_> = expanded.components.iter().map(|c| &c.actions).collect();
            format!("{errors:?} {actions:?}")
        }
    }
}

fn tap(source: &str, format: bool) {
    let answer = syntax_answer(source, format);
    let mut cases = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("syntax-cases")
        .unwrap();
    writeln!(cases, "({source:?}, {format}, {answer:?}),").unwrap();
    let line = serde_json::to_string(&(std::thread::current().name(), source)).unwrap();
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("inputs")
        .unwrap();
    writeln!(file, "{line}").unwrap();
}

fn parse(source: &str) -> Result<File, SyntaxError> {
    tap(source, false);
    contract_syntax::parse(source)
}

fn format(source: &str) -> Result<String, SyntaxError> {
    tap(source, true);
    contract_syntax::fmt::format(source)
}

//! @ref LLP 0001.003#1-the-laser-command — JSON lines and source revisions
mod args;
mod backend;
mod commands;
pub mod conformance;
mod format;
mod input;
mod nodes;
mod output;
mod query;
pub mod session;
mod session_compile;
mod session_names;
mod session_types;
mod test_support;
#[path = "../why/mod.rs"]
pub mod why;
pub use backend::install_stub_panic_filter;
use std::io::{BufRead, Write};

pub fn run(args: &[String], stdin: &mut dyn BufRead, stdout: &mut dyn Write) -> i32 {
    let human = args.iter().any(|a| a == "--human");
    let mut out = output::Output::new(stdout, human);
    let result = args::parse(args).and_then(|command| commands::execute(command, stdin, &mut out));
    let code = match result {
        Ok(code) => code,
        Err(message) => {
            let mut record = output::record("error", &laser_core::revision_of(&[]));
            record.set("message", message);
            out.emit(record);
            2
        }
    };
    if out.failed() { 2 } else { code }
}

#[cfg(test)]
mod review_tests;

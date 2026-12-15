use crate::{Shapes, Ty, TypeError};
use contract_syntax::{Expr, Span};
use std::fmt::Write;

fn hex(s: &[u8]) -> String {
    let mut text = String::new();
    for x in s {
        write!(text, "{x:02x}").unwrap();
    }
    text
}
pub(crate) fn record(
    op: &str,
    p: &[u32],
    a: &str,
    b: &str,
    c: &str,
    d: &str,
    code: u32,
    output: &[u8],
) {
    let words = p.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
    println!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}!",
        op,
        hex(&words),
        hex(a.as_bytes()),
        hex(b.as_bytes()),
        hex(c.as_bytes()),
        hex(d.as_bytes()),
        code,
        hex(output)
    )
}

pub(crate) fn site(i: u32) -> Span {
    Span::at(i, 1, i + 1, i % 3)
}
pub fn run() {
    eligibility::run();
    derivation::run();
    usage::run();
    initial::run();
    component_cases::run();
}

#[path = "component_cases.rs"]
pub(crate) mod component_cases;
#[path = "derive_cases.rs"]
pub(crate) mod derivation;
#[path = "closed_cases.rs"]
pub(crate) mod eligibility;
#[path = "initial_cases.rs"]
pub(crate) mod initial;
#[path = "cp_input.rs"]
pub(crate) mod input;
#[path = "use_cases.rs"]
pub(crate) mod usage;

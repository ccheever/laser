#[path = "fa_input.rs"]
pub mod input;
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
    record_raw(op, p, a, b, c, d.as_bytes(), code, output)
}
pub(crate) fn record_raw(
    op: &str,
    p: &[u32],
    a: &str,
    b: &str,
    c: &str,
    d: &[u8],
    code: u32,
    output: &[u8],
) {
    buffers(op, p, a.as_bytes(), b, c, d, code, output)
}
pub(crate) fn buffers(
    op: &str,
    p: &[u32],
    a: &[u8],
    b: &str,
    c: &str,
    d: &[u8],
    code: u32,
    output: &[u8],
) {
    let words = p.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
    println!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}!",
        op,
        hex(&words),
        hex(a),
        hex(b.as_bytes()),
        hex(c.as_bytes()),
        hex(d),
        code,
        hex(output)
    )
}

pub(crate) fn site(i: u32) -> Span {
    Span::at(i, 1, i + 1, i % 3)
}
pub fn run() {
    crate::refinements::sample_intervals();
    crate::refinements::sample_guards();
    crate::refinements::sample_eval();
    crate::refinements::sample_checks();
    crate::refinements::sample_store();
    crate::refinements::visit_protocol();
}

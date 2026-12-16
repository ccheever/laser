pub use crate::bridge::library::*;
pub fn line(args: &[String]) -> Vec<u8> {
    crate::parse::CommandLine::new(args).packet
}
pub fn web_args() -> (Vec<String>, bool) {
    let mut words = crate::args::arguments(&std::env::args_os().skip(2).collect::<Vec<_>>());
    let valid = words.findings.is_empty();
    if valid {
        words.argv.remove(0);
    } else {
        words.argv.clear()
    }
    (words.argv, valid)
}
pub fn native(args: &[std::ffi::OsString]) -> (Vec<String>, bool, bool) {
    let w = crate::args::arguments(args);
    (w.argv, w.findings.is_empty(), w.json)
}
pub fn refused(
    req: Option<&exact_op::Request>,
    argv: Vec<String>,
    d: exact_diag::Diagnostic,
) -> exact_op::Envelope {
    let input = req
        .map(|r| crate::render::receipt_input(r).1)
        .unwrap_or(serde_json::Value::Null);
    let receipt = exact_op::Receipt {
        tool: "exact".into(),
        version: crate::VERSION.into(),
        argv,
        input,
        elapsed_ms: 0,
    };
    crate::render::finish(
        req.map(|r| r.verb),
        exact_op::Outcome::refused(vec![d]),
        receipt,
        false,
    )
}

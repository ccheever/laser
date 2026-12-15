use super::{errors, run, AnalyzeError, Doc};
use contract_syntax::{Binding, Expanded, File, Span, Stmt};
use std::collections::{BTreeMap, BTreeSet};
fn check_with(file: &File, e: &Expanded, fault: Fault) -> Vec<AnalyzeError> {
    let op = match fault {
        Fault::None => 3,
        Fault::DeriveChain => 100,
        Fault::BeforeWrite => 101,
        Fault::Exclusive => 102,
        Fault::CalledWrite => 103,
    };
    errors(op, &Doc::expanded(file, e))
}
fn later_read(
    body: &[Stmt],
    written: &mut BTreeSet<&str>,
    derives: &BTreeMap<&str, &Binding>,
) -> bool {
    let mut d = Doc::new();
    let at = Span::point(1, 1);
    d.open(255, "", at);
    d.open(5, "", at);
    for name in written.iter() {
        d.leaf(99, name, at)
    }
    for name in derives.keys() {
        d.leaf(9, name, at)
    }
    d.open(20, "", at);
    d.stmts(body);
    d.close();
    d.close();
    d.close();
    !run(10, &d).is_empty()
}

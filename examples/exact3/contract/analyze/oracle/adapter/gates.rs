use super::{errors, AnalyzeError, Doc};
use contract_syntax::{Component, FnDecl, Span};
fn check(c: &Component, fns: &[FnDecl]) -> Vec<AnalyzeError> {
    let mut d = Doc::new();
    d.open(255, "", Span::point(1, 1));
    d.functions(fns);
    d.component(5, c);
    d.close();
    errors(2, &d)
}

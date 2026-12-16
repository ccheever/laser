use crate::fv::Loan;
use contract::forma_params::AppParams;
use exact_forma::Diagnostic;
pub fn location(file: &str, d: &Diagnostic, app: &AppParams) -> Loan {
    let mut l = Loan::default();
    l.text(file);
    l.diag(d);
    l.num(app.files.len().try_into().unwrap());
    l.num(app.packages.len().try_into().unwrap());
    l.num(app.tokens.len().try_into().unwrap());
    for path in &app.files {
        l.text(path);
    }
    for source in &app.packages {
        l.num(source.source_id);
        l.text(&source.home);
    }
    for token in &app.tokens {
        let span = token.param.default_span;
        l.num(span.line);
        l.num(span.col);
        l.num(span.source_id);
        l.text(&token.identity);
        l.text(&token.token);
        l.text(&token.full);
    }
    l
}

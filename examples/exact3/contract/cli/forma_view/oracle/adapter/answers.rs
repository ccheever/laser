use crate::fv::Loan;
use serde_json::Value;

pub(super) fn temp_name(name: &str) -> bool {
    let result = crate::fv_bindings::cli_fv_temp_name(name.as_bytes()).unwrap();
    result
}
pub(super) fn no_token(folding: &exact_forma::Folding, name: &str) -> Value {
    let mut loan = Loan::default();
    loan.text(name);
    for icon in &folding.icons {
        loan.text(&icon.name)
    }
    loan.write(1, 0)
}
pub(super) fn diagnostic(file: &str, d: &exact_forma::Diagnostic) -> Value {
    let mut loan = Loan::default();
    loan.text(file);
    loan.opt(None);
    loan.diag(d);
    loan.write(2, 0)
}
pub(super) fn located(
    file: &str,
    d: &exact_forma::Diagnostic,
    app: &contract::forma_params::AppParams,
) -> Value {
    let mut d = d.clone();
    let declaring = contract::forma_params::relocate(&mut d, app);
    let mut loan = Loan::default();
    loan.text(file);
    loan.opt(declaring.as_deref());
    loan.diag(&d);
    loan.write(2, 0)
}
pub(super) fn refused(file: &str, all: Vec<exact_forma::Diagnostic>) -> Value {
    let mut loan = Loan::default();
    loan.text(file);
    for d in all {
        loan.diag(&d)
    }
    loan.write(3, 0)
}
pub(super) fn modes_of(axes: &[exact_forma::Axis], tuple: usize) -> Value {
    let mut loan = Loan::default();
    loan.axes(axes);
    loan.write(4, tuple as u64)
}

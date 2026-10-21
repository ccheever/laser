use super::parser_integration::{checked, errors};
use super::*;

#[test]
fn i0_trace_value_contract_and_test_boundary() {
    errors("test \"probe\" { trace_value(42) }", &[]);
    errors("fn bad() { trace_value(42) }", &["E_UNSUPPORTED"]);
}

#[test]
fn p14_heterogeneous_integer_shift_counts() {
    errors(
        "fn shift(n: i64, shift: i53) -> i64 ! {trap} { n >> shift }",
        &[],
    );
    errors(
        "fn shift(n: u8, shift: size) -> u8 ! {trap} { n << shift }",
        &[],
    );
    errors("fn bad(n: i64) { n >> 1.0 }", &["E_TYPE_MISMATCH"]);
}

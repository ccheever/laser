use super::parser_integration::{checked, errors};
use super::*;

#[test]
fn predicates_reject_nonlocal_exits() {
    for source in [
        "fn f() -> i53 requires { return 3 } ensures result == 9 { 9 }",
        "fn f() -> bool ensures { return true } { false }",
        "type R = i53 where { return true }",
    ] {
        let (_, d) = checked(source);
        has(&d, "E_TYPE_MISMATCH");
    }
    for source in [
        "fn f(x: Option<bool>) -> Option<bool> requires x? { x }",
        "fn f(x: Option<bool>) -> Option<bool> ensures x? { x }",
        "type R = i53 where Some(true)?",
    ] {
        let (_, d) = checked(source);
        has(&d, "E_INVALID_TRY");
    }
    errors(
        "fn f() -> bool requires { let check = || { return true }\n check() } { true }",
        &[],
    );
}

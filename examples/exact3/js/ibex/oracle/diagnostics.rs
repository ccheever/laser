#[test]
fn harvest_diagnostic() {
    assert_eq!(
        ibx_diagnostic(8, "λ", ""),
        "the module exports no pump function `λ`"
    );
}

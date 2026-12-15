#[test]
fn harvest_diagnostic() {
    assert_eq!(
        ibx_diagnostic(8, "λ", ""),
        "the module exports no pump function `λ`"
    );
    assert_eq!(ibx_diagnostic(6, "a", "β"), "a: param shape: β");
    assert_eq!(ibx_diagnostic(7, "a", "β"), "a: return shape: β");
}

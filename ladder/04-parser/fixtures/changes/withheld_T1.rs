use exact_lexer::dump;

#[test]
fn withheld_t1_t1w_if_value() {
  assert_eq!(dump("fn f(a: number): number = if\n"), "{\"error\":\"syntax-keyword-as-value\",\"message\":\"`if` is reserved in Contract (it shapes an expression), so it is not a value\",\"line\":1,\"col\":27}");
}

// The acceptance examples from REQUEST.md (task T1), plus the edges around them.
use exact_lexer::dump;

/// `fn f(a: number): number = a + a + …` with `count` operands.
fn sum_of(count: usize) -> String {
    format!(
        "fn f(a: number): number = {}\n",
        vec!["a"; count].join(" + ")
    )
}

#[test]
fn keyword_as_value() {
    assert_eq!(dump("fn f(a: number): number = when + 1\n"), "{\"error\":\"syntax-keyword-as-value\",\"message\":\"`when` is reserved in Contract (it shapes an expression), so it is not a value\",\"line\":1,\"col\":27}");
}

#[test]
fn list_missing_comma() {
    assert_eq!(dump("fn f(a: number): number[] = [1 2]\n"), "{\"error\":\"syntax-expected\",\"message\":\"expected `,` or `]` in a list, found number 2\",\"line\":1,\"col\":32}");
}

#[test]
fn expression_depth() {
    assert_eq!(dump(&sum_of(106)), "{\"error\":\"syntax-expression-depth\",\"message\":\"this expression is more than 100 operations deep: split it into `derive`s\",\"line\":1,\"col\":27}");
}

#[test]
fn expression_depth_limit_is_inclusive() {
    // 99 `+` over 100 leaves: the root is exactly 100 deep.
    assert!(dump(&sum_of(100)).starts_with("{\"fn\":\"f\""));
    assert!(dump(&sum_of(101)).starts_with("{\"error\":\"syntax-expression-depth\""));
}

#[test]
fn expression_depth_reported_where_crossed() {
    // 100 unary minuses over `a` make 101 levels: the first `-`, at col 27, crosses.
    let src = format!("fn f(a: number): number = {}a\n", "-".repeat(100));
    assert!(dump(&src).ends_with("\"line\":1,\"col\":27}"));
    // 110 of them: the 11th `-` has 101 levels under it, so it crosses, at col 27 + 10.
    let src = format!("fn f(a: number): number = {}a\n", "-".repeat(110));
    assert!(dump(&src).ends_with("\"line\":1,\"col\":37}"));
}

#[test]
fn parentheses_add_no_depth() {
    let src = format!(
        "fn f(a: number): number = {}a{}\n",
        "(".repeat(110),
        ")".repeat(110)
    );
    assert!(dump(&src).starts_with("{\"fn\":\"f\""));
}

#[test]
fn deep_nesting_is_refused_not_overflowed() {
    let shapes = [
        ("[", "]"),
        ("(", ")"),
        ("g(", ")"),
        ("match a { case some(v) => ", ", case none => a }"),
        ("`${", "}`"),
    ];
    for (open, close) in shapes {
        let src = format!(
            "fn f(a: number): number = {}a{}\n",
            open.repeat(1_000),
            close.repeat(1_000)
        );
        assert!(
            dump(&src).starts_with("{\"error\":\"syntax-expression-depth\""),
            "{open}"
        );
    }
}

#[test]
fn literals_are_values_until_called() {
    assert!(dump("fn f(a: number): boolean = true\n").starts_with("{\"fn\":\"f\""));
    assert!(dump("fn f(a: number): number = none(1)\n")
        .contains("(it is a literal), so it names no shape or function"));
    assert!(dump("fn f(a: number): number = 1 + some\n").contains(
        "`some` is reserved in Contract (it shapes an expression), so it is not a value"
    ));
}

#[test]
fn found_token_descriptions() {
    assert!(dump("fn f(a: number): number[] = [1 \"s\"]\n").contains("found a string"));
    assert!(dump("fn f(a: number): number[] = [1 x]\n").contains("found `x`"));
    // Inside brackets a line break is joined, so reach a line's end outside them.
    assert!(dump("fn f(a: number): number = a ? 1\n").contains("found end of line"));
}

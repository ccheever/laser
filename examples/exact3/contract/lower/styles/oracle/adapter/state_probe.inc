fn sample(shape: &str, under: &Expr) {
    let mut chars = shape.chars();
    let value = tree(&mut chars, &mut 0);
    assert_eq!(chars.next(), None);
    let condition = Expr::Ident("on".into(), Span::point(501, 1));
    let outer = Span::point(502, 1);
    let expected = choose(condition.clone(), value.clone(), under.clone(), outer);
    let actual = crate::states::choose(condition, value, under.clone(), outer);
    assert_eq!(actual, expected, "{shape} with {under:?}");
}

#[test]
fn choices() {
    run();
    // With no base, repeated paths grow the condition chain beyond
    // the initial buffer. Exercise both left and right nesting.
    let none = Expr::None(Span::point(503, 2));
    for n in [8, 24] {
        sample(&format!("{}n{}", "t".repeat(n), "v".repeat(n)), &none);
        sample(&format!("{}n", "tv".repeat(n)), &none);
    }
}

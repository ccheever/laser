
/// Compare private migration calls on the installed and stock parsers.
pub fn repair_samples() {
    for source in [
        "", "optio", "option", "# option", "option<", "fn a(x: option<string>) -> option<string> = x\n",
        "component A:\n  state x: option<number> = none\n  view:\n    text \"ok\"\n",
        "fn a(option: number) -> bool = option<2\n", "component A:\n  view:\n    text \"option<number>\"\n",
        "fn f(rows: option<string>[]) -> number = 1\n",
    ] {
        println!("optional {:?}", shorten_optional_types(source.to_owned()));
    }
    for (offset, prefix) in [(0, ""), (1, "other "), (3, "id=4 ")] {
        for value in ["", "2", "-8", "a", "\"abc\"", "a.b", "f(2, 3)", "(x + y)", "[1,2]", "(x", "true", "-v"] {
            for suffix in ["", " following", " other=3"] {
                let src = format!("{prefix}width={value}{suffix}");
                let (tokens, errors) = Lexer::tokenize_recovering(&src, Span::point(1,1));
                assert!(errors.is_empty());
                match attribute_value_end(&tokens, offset) {
                    Ok(end) => println!("attribute {end:?}"),
                    Err(e) => println!("attribute {} {:?} {:?}", e.id, e.span, e.message),
                }
            }
        }
    }
}

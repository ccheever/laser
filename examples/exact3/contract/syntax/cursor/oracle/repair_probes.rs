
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
    for value in ["-40", "-0", "-0.5", "-1e300", "- 1", "8", "2.5", "-x", "!x", "a - b", "-(1 + 2)", "-8 + a", "-(1)", "-(\n  1\n)"] {
        for suffix in ["", "px", " px", "\npx", "foo"] {
            let src = format!("{value}{suffix}");
            let (tokens, errors) = Lexer::tokenize_recovering(&src, Span::point(1,1));
            assert!(errors.is_empty());
            let mut p = Parser::for_file(tokens, &src);
            let result = p.attr_value();
            let check = result.as_ref().map(|e| p.unquoted_unit("margin-top", e));
            println!("unit {result:?} {check:?} {} {}", p.pos, p.last);
        }
    }
}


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
    for source in [
        "", ":", "{", "width=2", "width=2 height=-4", "width=2 width=3",
        "autofocus", "autofocus autofocus", "autofocus=true autofocus", "autofocus autofocus=false",
        "style=red", "style=\"red\"", "style=red style=blue", "style=red style=\"blue\"",
        "margin=1 margin-top=-8 margin-bottom=2", "margin=1 margin=2", "margin-top=-8foo",
        "1 2", "1 + a width=4", "\"hello\"", "x", "ios.x=1", "ios.x=2 ios.x=3",
        "web.a=2 web.b=3", "x: 4", "a=(", "a=2\nwidth=3", "width=10foo", "a=1 ;",
        "left=-1.25", "a=2 b=", "style=1 style=2foo",
    ] {
        for continued in [false,true] {
            let (tokens, errors) = Lexer::tokenize_recovering(source, Span::at(1,1,1,51));
            assert!(errors.is_empty());
            let mut p = Parser::for_file(tokens, source);
            let mut attrs = Vec::new();
            let mut positional = Vec::new();
            let ahead = p.at_continuation();
            let result = p.attr_line(&mut positional, &mut attrs, continued, None);
            println!("element {ahead} {result:?} {attrs:?} {positional:?} {} {} {:?}", p.pos, p.last, p.margin_ranges);
        }
    }
}

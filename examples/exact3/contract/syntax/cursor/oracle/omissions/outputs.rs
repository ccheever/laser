
/// Record private helper results and public CST and diagnostic fields.
pub fn installed_observations() {
    for word in ["none", "if", "prop", "resources", "actions", "any"] {
        println!(
            "{:?}",
            (
                is_reserved(word),
                names::reserved_message(word),
                names::section_hint(word)
            )
        );
    }
    let mut p = Parser::new(Lexer::tokenize("web.href=x", 1).unwrap());
    println!("{:?}", (p.platform_attr_name(), p.pos));
    for _ in 0..12 {
        println!("{:?}", p.fresh_opt_var());
    }
    let line = Lexer::tokenize("timer ms=250 action=tick", 1).unwrap();
    println!("{:?}", names::timer_hint("timer", &line));
    let span = Span::point(2, 4);
    p.retired_view(span, "if");
    println!("{:?}", p.retired);
    let component = "component A\n  state open = false\n  view\n    text \"ok\"\n";
    for src in [component, "\u{feff}from // word\r\n", "a = 3px\n"] {
        println!("{:?}", crate::lex_cst(src));
        println!("{:?}", crate::parse_cst(src));
        println!(
            "{:?}",
            crate::measure_edit_geometry(src, "if flag\n  text \"ok\"\n", component)
        );
    }
    let property = "after \"flip\" \"flips open\":\n  expect state open == not old\n";
    for src in [
        component.to_owned() + property,
        property.to_owned() + component,
    ] {
        println!("{:?}", crate::parse_source_all(&src, 9).err());
    }
    println!("{:?}", names::PLATFORM_KEYS.contains(&"web"));
    let tree = crate::parse_cst(component);
    println!(
        "{:?}",
        (
            tree.text(),
            tree.is_balanced(),
            tree.node_count(),
            tree.token_count()
        )
    );
    let source = "a.f(25)";
    let mut p = Parser::for_file(Lexer::tokenize(source, 1).unwrap(), source);
    let at = p
        .tokens
        .iter()
        .find(|t| matches!(t.kind, TokenKind::Number(_)))
        .unwrap()
        .span;
    println!("{:?}", p.number_spelling(at));
    p.pos = p
        .tokens
        .iter()
        .rposition(|t| t.kind == TokenKind::Punct(")"))
        .unwrap()
        + 1;
    println!("{:?}", p.method_edits(0, "f", 1).len());
    for src in [
        component.to_owned() + component,
        "component A\n  view\n    input min=-1e999\n".to_owned(),
        "component none\n  view\n    input\n".to_owned(),
    ] {
        println!("{:?}", crate::parse_source_all(&src, 9).err());
        println!("{:?}", crate::parse(&src).err());
    }
}

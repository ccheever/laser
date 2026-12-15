/// Test-only projection of the six parent-visible parser entries.
pub fn steps_probe(src: &str, op: u32) -> String {
    let Ok(tokens) = crate::Lexer::tokenize(src, 1) else {
        return "lex".into();
    };
    let mut p = Parser::for_file(tokens, src);
    let value = match op {
        0 => format!("{:?}", p.step()),
        1 => format!("{:?}", p.test_decl()),
        2 => format!("{:?}", p.font_decl()),
        3 => format!("{:?}", p.sound_decl()),
        4 => format!("{:?}", p.str_lit("a value")),
        5 => format!("{:?}", p.step_number("a number")),
        _ => unreachable!(),
    };
    format!(
        "{value} {} {:?} {:?}",
        p.pos, p.names.names, p.expression_ranges
    )
}

fn parser_messages() {
    use exact_sdui_server::{
        compile_tex_to_wire,
        expr_parser::{parse_formula, parse_interp, ParseCtx},
    };
    for (i, (code, token, input)) in [
        (1, 0, "x".repeat(4097)),
        (2, 0, "x".repeat(1025)),
        (3, 0, "{".repeat(50)),
        (4, 0, "x".repeat(256)),
        (5, 0, "x_".into()),
        (6, 0, "{".into()),
        (7, 1, r"\unknown".into()),
        (7, 4, r"2.75 + x\nonesuch".into()),
        (8, 0, r"\sqrt[2".into()),
        (9, 0, r"\left x".into()),
        (10, 0, r"\left(x".into()),
        (12, 0, r"\begin{matrix}x\end{bmatrix}".into()),
        (13, 0, r"\begin{matrix}x".into()),
        (124, 0, "^".into()),
        (125, 0, "_".into()),
        (221, 0, "x}".into()),
        (226, 0, "a & b".into()),
        (227, 0, r"a \\ b".into()),
        (121, 0, "x^}".into()),
        (126, 0, "x_&".into()),
        (127, 0, r"x^\\".into()),
        (213, 0, r"\end{x}".into()),
        (305, 0, "x^2".repeat(100)),
        (11, 0, r"\begin{\text{M}\alpha}".into()),
    ]
    .into_iter()
    .enumerate()
    {
        let e = compile_tex_to_wire(&input).unwrap_err();
        let input = if code == 11 { "Mα".to_string() } else { input };
        test(
            "texmsg",
            i,
            format!(
                "ss_check_parser(tex: true,code: {code},token: {token},s: {},expected: {})",
                bytes(input.as_bytes()),
                bytes(e.as_bytes())
            ),
        );
    }
    let ctx = ParseCtx {
        cells: &BTreeMap::new(),
        calcs: &BTreeMap::new(),
        tables: &[],
        loop_var: None,
    };
    for (i, (code, s)) in [
        (1, "\"bad"),
        (3, "-------------------1"),
        (6, "missing"),
        (12, "{unclosed"),
    ]
    .into_iter()
    .enumerate()
    {
        let e = if code == 12 {
            parse_interp(s, &ctx)
        } else {
            parse_formula(s, &ctx)
        }
        .unwrap_err();
        test(
            "exprmsg",
            i,
            format!(
                "ss_check_parser(tex: false,code: {code},token: 0,s: {},expected: {})",
                bytes(s.as_bytes()),
                bytes(e.0.as_bytes())
            ),
        );
    }
}

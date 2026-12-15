use exact_sdui_server::{compile_tex_to_wire, lower_math_rules_to_vector, parse_tex_to_math_ast};
use exact_sdui_wire::math_layout::{decode_math_ast, layout_math, GlyphMetrics, MathTextMeasurer};
include!(env!("MATH_MEASURER"));

fn math() {
    let (equations, negative) = include!(env!("MATH_CASES"));
    let mut inputs: Vec<String> = equations.iter().map(|s| s.to_string()).collect();
    inputs.extend(negative);
    for s in [
        "",
        "x",
        "1.2..",
        r"\left( a+b \right)",
        r"\text{A\alpha +b}",
        r"\sqrt x",
        r"\frac12",
        r"\sqrt[12]x",
        r"x^a_b",
        r"\mathrm{abc}",
        r"\begin{bmatrix}1&2\\3&4\end{bmatrix}",
        r"\begin{matrix}1\end{matrix}",
        r"\left\lbrace a\right.",
        r"\unknown",
        "^",
        "{",
        "x_",
        r"\sqrt[2",
        r"\left(x",
        r"\left x",
        r"\begin{matrix}x",
        r"\begin{matrix}x\end{bmatrix}",
        "λ+😊",
        r"\lim \to \neq \geq \infty",
        r"\left\sum x\right.",
    ] {
        inputs.push(s.into());
    }
    inputs.push("x".repeat(256));
    inputs.push("x".repeat(1025));
    let mut ri = 0;
    for (i, s) in inputs.iter().enumerate() {
        let (code, w) = match compile_tex_to_wire(s) {
            Ok(w) => {
                let ast = parse_tex_to_math_ast(s).unwrap();
                assert_eq!(decode_math_ast(&w).unwrap(), ast);
                if i < equations.len() {
                    for pt in [17.0, 28.0, 53.0, 106.0] {
                        for bold in [false, true] {
                            let lay = layout_math(&ast, pt, bold, &ProportionalMeasurer);
                            let mut b = vec![];
                            b.extend(lay.width.to_le_bytes());
                            b.extend(lay.height.to_le_bytes());
                            for rule in &lay.rules {
                                b.extend(rule.thickness.to_le_bytes());
                                b.extend((rule.points.len() as u32).to_le_bytes());
                                for (x, y) in &rule.points {
                                    b.extend(x.to_le_bytes());
                                    b.extend(y.to_le_bytes());
                                }
                            }
                            let wire = lower_math_rules_to_vector(&lay).unwrap();
                            test(
                                "rule",
                                ri,
                                format!(
                                    "ss_check_math(s: {},code: 0,wire: {},rule: true)",
                                    bytes(&b),
                                    bytes(&wire)
                                ),
                            );
                            ri += 1;
                        }
                    }
                }
                (0, w)
            }
            Err(e) => {
                let code = match e.as_str() {
                    "TeX input exceeds 4 KiB ceiling" => 1,
                    "TeX token budget exceeded" => 2,
                    "math nesting exceeds depth 12" => 3,
                    "math node count exceeds 256" => 4,
                    "unexpected end of TeX math" => 5,
                    "unclosed `{` in TeX math" => 6,
                    _ if e.starts_with("unsupported TeX command") => 7,
                    _ if e.starts_with("unclosed `[`") => 8,
                    _ if e.starts_with("expected delimiter") => 9,
                    _ if e.starts_with("missing \\right") => 10,
                    _ if e.starts_with("unsupported TeX environment") => 11,
                    _ if e.starts_with("mismatched") => 12,
                    _ if e.starts_with("unclosed matrix") => 13,
                    "unexpected trailing TeX token: RBrace" => 221,
                    "unexpected trailing TeX token: Amp" => 226,
                    "unexpected trailing TeX token: DoubleSlash" => 227,
                    "unexpected token in TeX math: Caret" => 124,
                    _ => panic!("{e}"),
                };
                (code, vec![])
            }
        };
        test(
            "tex",
            i,
            format!(
                "ss_check_math(s: {},code: {code},wire: {},rule: false)",
                lit(s),
                bytes(&w)
            ),
        );
    }
}

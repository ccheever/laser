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
    for s in [
        r"\begin{cases}",
        r"\begin{\text{M}\alpha}",
        r"\end{x}",
        r"x^}",
        r"y_&",
        r"z^\\",
        "_",
        "x}",
        "x&",
        r"x\\",
        r"\frac{a}{b}",
        r"\sqrt[2]{x}",
    ] {
        inputs.push(s.into());
    }
    for n in [31, 32, 33, 64] {
        for sep in ["&", r"\\"] {
            inputs.push(format!(
                r"\begin{{matrix}}{}\end{{matrix}}",
                vec!["x"; n].join(sep)
            ));
        }
    }
    inputs.extend([
        " ".repeat(4096),
        "x".repeat(1024),
        "x".repeat(255),
        "x^2".repeat(100),
    ]);
    let mut ri = 0;
    for (i, s) in inputs.iter().enumerate() {
        let (code, w) = match compile_tex_to_wire(s) {
            Ok(w) => {
                let ast = parse_tex_to_math_ast(s).unwrap();
                match decode_math_ast(&w) {
                    Ok(decoded) => assert_eq!(decoded, ast),
                    Err(exact_sdui_wire::WireError::BudgetExceeded)
                        if s.starts_with(r"\begin{matrix}")
                            && (s.matches('&').count() >= 32 || s.matches(r"\\").count() >= 32) =>
                    {
                        ()
                    }
                    Err(e) => panic!("decode {s}: {e:?}"),
                }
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
                    "unexpected token in TeX math: RBrace" => 121,
                    "unexpected token in TeX math: Underscore" => 125,
                    "unexpected token in TeX math: Amp" => 126,
                    "unexpected token in TeX math: DoubleSlash" => 127,
                    "math AST ceiling exceeded: BudgetExceeded" => 305,
                    "math AST ceiling exceeded: DepthExceeded" => 307,
                    r#"unexpected trailing TeX token: Cmd("end")"# => 213,
                    _ => panic!("{e}"),
                };
                if code == 11 {
                    (
                        code,
                        e.strip_prefix("unsupported TeX environment `")
                            .unwrap()
                            .strip_suffix('`')
                            .unwrap()
                            .as_bytes()
                            .to_vec(),
                    )
                } else {
                    (code, vec![])
                }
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

    use exact_sdui_wire::math_layout::{MathLayout, MathRule};
    for (i, (size, thickness)) in [
        (10.0, Some(f32::NAN)),
        (10.0, Some(1.0)),
        (100000.0, None),
        (f32::from_bits(100000.0f32.to_bits() + 1), None),
        (f32::from_bits(100000.0f32.to_bits() - 1), None),
    ]
    .into_iter()
    .enumerate()
    {
        let layout = MathLayout {
            width: size,
            height: 10.0,
            baseline: 8.0,
            runs: vec![],
            rules: thickness
                .into_iter()
                .map(|thickness| MathRule {
                    points: vec![(0., 0.), (200000., 0.)],
                    thickness,
                })
                .collect(),
        };
        let mut raw = size.to_le_bytes().to_vec();
        raw.extend(layout.height.to_le_bytes());
        if let Some(t) = thickness {
            raw.extend(t.to_le_bytes());
            raw.extend(2u32.to_le_bytes());
            for x in [0., 0., 200000., 0f32] {
                raw.extend(x.to_le_bytes());
            }
        }
        let (wire, message) = match lower_math_rules_to_vector(&layout) {
            Ok(w) => (w, String::new()),
            Err(e) => (vec![], e),
        };
        test(
            "rulelimit",
            12 + i,
            format!(
                "ss_check_rule_edge(s: {},wire: {},message: {})",
                bytes(&raw),
                bytes(&wire),
                lit(&message)
            ),
        );
    }
    for (i, (n, count, width, x)) in [
        (1, 1, 1.0, 0.),
        (2, 1, 1., 0.),
        (2, 256, 1., 0.),
        (2, 257, 1., 0.),
        (2048, 1, 1., 0.),
        (2049, 1, 1., 0.),
        (7277, 1, 1., 0.),
        (7278, 1, 1., 0.),
        (2, 1, 0.4, 100000.),
        (2, 1, 64.5, 100001.),
        (2, 1, f32::NAN, 0.),
        (2, 1, 1., f32::INFINITY),
    ]
    .into_iter()
    .enumerate()
    {
        let mut points = vec![(0., 0.); n];
        points[0].0 = x;
        let layout = MathLayout {
            width: 0.,
            height: 0.,
            baseline: 0.,
            runs: vec![],
            rules: vec![
                MathRule {
                    points,
                    thickness: width
                };
                count
            ],
        };
        let expected = lower_math_rules_to_vector(&layout)
            .err()
            .unwrap_or_default();
        test(
            "rulelimit",
            i,
            format!(
                "ss_check_rule_limit(n: {n},count: {count},width: {},x: {},expected: {})",
                width.to_bits(),
                x.to_bits(),
                lit(&expected)
            ),
        );
    }
}

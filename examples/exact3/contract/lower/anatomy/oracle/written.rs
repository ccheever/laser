// A string occurrence is represented by its original bytes. The expected
// names use the Rust visitor's blanked string and may have different offsets.
fn written_cases() {
    use contract_syntax::{BinOp, TemplatePart};
    fn project_text(e: &Expr, text: &mut String, rows: &mut Vec<u32>) -> u32 {
        let row = match e {
            Expr::Str(s, _) => {
                let pos = text.len();
                text.push_str(s);
                [1, pos as u32, s.len() as u32]
            }
            Expr::Binary(BinOp::Add, a, b, _) | Expr::Ternary(_, a, b, _) => {
                let kind = if matches!(e, Expr::Ternary(..)) { 3 } else { 2 };
                [
                    kind,
                    project_text(a, text, rows),
                    project_text(b, text, rows),
                ]
            }
            Expr::Template(parts, _) => {
                let mut left = None;
                for part in parts {
                    let id = match part {
                        TemplatePart::Text(t) => {
                            project_text(&Expr::Str(t.clone(), Span::default()), text, rows)
                        }
                        TemplatePart::Expr(x) => project_text(x, text, rows),
                    };
                    if let Some(prev) = left {
                        rows.extend([2, prev, id]);
                    }
                    left = Some((rows.len() / 3 - 1) as u32);
                }
                return left.unwrap();
            }
            _ => [0, 0, 0],
        };
        rows.extend(row);
        (rows.len() / 3 - 1) as u32
    }
    let span = Span::default();
    let s = |v: &str| Expr::Str(v.to_string(), span);
    let hole = || Expr::Ident("tone".into(), span);
    let add = |a, b| Expr::Binary(BinOp::Add, Box::new(a), Box::new(b), span);
    let branch = |a, b| Expr::Ternary(Box::new(hole()), Box::new(a), Box::new(b), span);
    let mut cases = vec![
        s("cards.a cards.b"),
        s("'cards.a' URL(cards.b) #cards.c cards.d"),
        s("\"á\" #abc cards.a/é cards.b"),
        s("xUrl(cards.x) cards.y"),
        s("cards. cards.xx-x cards.a_b"),
        add(branch(s("'"), s("")), s(" cards.blocked")),
        add(branch(s("'"), s("'")), s("cards.x' cards.y")),
        add(s("url("), add(hole(), s("cards.no) cards.yes"))),
        add(s("cards.a"), branch(s(""), s("."))),
        branch(add(hole(), s("cards.a")), s("cards.b")),
        Expr::Template(
            vec![
                TemplatePart::Text("cards.".into()),
                TemplatePart::Expr(hole()),
                TemplatePart::Text(" cards.ok".into()),
            ],
            span,
        ),
    ];
    for a in [
        s(""),
        s("a"),
        s("-"),
        s(" "),
        s("."),
        hole(),
        branch(s(""), s(" ")),
    ] {
        for b in [s(""), s("!"), s("_"), hole(), branch(s("x"), s(" "))] {
            cases.push(add(a.clone(), add(s(""), add(s("cards.a cards.b"), b))));
        }
    }
    for e in cases {
        let (mut text, mut rows) = (String::new(), vec![]);
        project_text(&e, &mut text, &mut rows);
        let mut texts = vec![];
        let quote = match written(&e, false, false, None, &mut texts) {
            None => 0,
            Some('\0') => 256,
            Some(c) => c as u32,
        };
        let mut names = Vec::new();
        for (bare, left, right) in texts {
            for (at, w) in word_spans(&bare) {
                if w.starts_with("cards.")
                    && !(left && at == 0 || right && at + w.len() == bare.len())
                {
                    names.extend_from_slice(w.as_bytes());
                    names.push(0);
                }
            }
        }
        println!(
            "written\t{:?}\t{rows:?}\t{quote}\t{names:?}",
            text.as_bytes()
        );
    }
}

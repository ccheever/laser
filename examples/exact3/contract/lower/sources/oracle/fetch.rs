use contract_syntax::{SourceLine, SourceWord, Stmt};
fn fetch_vectors() {
    for s in origin_inputs() {
        for serving in [false, true] {
            let (tag, v) = match grant(s, serving) {
                Ok(v) => (0, v),
                Err(v) => (1, v),
            };
            println!(
                "grant\t{}\t{serving}\t{tag}\t{}",
                hex(s.as_bytes()),
                hex(v.as_bytes())
            );
        }
    }
    let file = contract_syntax::parse(include_str!("products.contract")).unwrap();
    let mut decl = file.sources[0].clone();
    let mut samples = expression_inputs();
    samples.extend([
        "",
        "}{",
        "{}",
        "{a}{b}{c}",
        "{secret:}",
        "π{secret:z}{secret:x.y}",
        "{secret:a}bad{",
        "{a}{b}}",
        "secret:x",
        "{x:}{secret:π}",
    ]);

    for (i, sample) in samples.iter().enumerate() {
        let mut spans = Vec::new();
        let tag = match expressions(sample) {
            Ok(exprs) => {
                for e in exprs {
                    spans.extend([
                        crate::pack::count(e.as_ptr() as usize - sample.as_ptr() as usize),
                        crate::pack::count(e.len()),
                    ]);
                }
                0
            }
            Err(msg) => {
                if msg.starts_with("a `{`") {
                    1
                } else {
                    2
                }
            }
        };
        println!(
            "expressions\t{}\t{tag}\t{}",
            hex(sample.as_bytes()),
            words(&spans)
        );
        let mut span = decl.span;
        span.line = crate::pack::count(i) + 10;
        decl.lines.push(SourceLine {
            key: "header".into(),
            span,
            words: vec![
                SourceWord::Bare("X".into()),
                SourceWord::Quoted(sample.to_string()),
            ],
        });
    }
    let mut alt = decl.lines.last().unwrap().clone();
    alt.key = "other".into();
    decl.lines.push(alt.clone());
    alt.key = "header".into();
    alt.words[1] = SourceWord::Number("{secret:no}".into());
    decl.lines.push(alt.clone());
    alt.words.pop();
    decl.lines.push(alt);
    for lines in [decl.lines.clone(), Vec::new()] {
        decl.lines = lines;
        let mut pack = Pack::default();
        pack.lines(&decl);
        let mut expected = Vec::new();
        for (secret, span) in contract_lower::header_secrets(&decl) {
            let i = decl.lines.iter().position(|l| l.span == span).unwrap();
            let original = match &decl.lines[i].words[1] {
                SourceWord::Quoted(v) => v,
                _ => unreachable!(),
            };
            let offset = secret.as_ptr() as usize - original.as_ptr() as usize;
            expected.extend([
                crate::pack::count(i),
                pack.rows[16 * i + 8] + crate::pack::count(offset),
                crate::pack::count(secret.len()),
            ]);
        }
        println!(
            "secrets\t{}\t{}\t{}",
            hex(&pack.data),
            words(&pack.rows),
            words(&expected)
        );
    }
    let src = include_str!("products.contract")
        .replace("  view:", &format!("{}  view:", SINGLE_REPLY_USES[2].0));
    let f = contract_syntax::parse(&src).unwrap();
    let mut actions = f.components[0].actions[0].body.clone();
    actions.insert(
        0,
        Stmt::Command {
            name: "products".into(),
            args: vec![],
            span: decl.span,
        },
    );
    let mut pack = Pack::default();
    pack.statements(&actions);
    for cmd in [false, true] {
        for name in ["products", "missing", "product"] {
            let hit = contract_lower::send_using(&actions, name, cmd)
                .map(|span| crate::pack::count(pack.spans.iter().position(|s| s == &span).unwrap()))
                .unwrap_or(u32::MAX);
            println!(
                "send\t{}\t{}\t{}\t{cmd}\t{hit}",
                hex(&pack.data),
                words(&pack.rows),
                hex(name.as_bytes())
            );
        }
    }
}

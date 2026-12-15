// Record private Rust validation outcomes, including precedence when
// more than one field is invalid. The K replay compares full diagnostics.
fn validate(op: Op) {
    let mut row = vec![5];
    blob(&mut row, &packet(&[op.clone()]));
    let err = crate::edit::valid(&op).err().unwrap_or_default();
    blob(&mut row, &errors(&err).unwrap());
    emit(&row);
}
pub fn harvest() {
    let add = |kind: Option<String>,
               value: &str,
               meta: Vec<String>,
               whens: Vec<crate::WhenLine>,
               before: Option<String>| Op::AddToken {
        name: "new".into(),
        kind,
        value: value.into(),
        meta,
        whens,
        before,
        comment: None,
    };
    for n in [4095, 4096, 4097] {
        let name = "a".repeat(n);
        validate(Op::RemoveToken { name: name.clone() });
        validate(Op::SetDial {
            name: "zoom".into(),
            value: format!(" \t{name}  "),
        });
        validate(add(Some(name.clone()), "", vec![], vec![], None));
        validate(add(Some(name.clone()), "1", vec![], vec![], None));
        validate(add(
            None,
            "1",
            vec![format!("k=\"{}\"", "a".repeat(n - 2))],
            vec![],
            None,
        ));
        validate(Op::SetParam {
            name: format!("A.{}", "a".repeat(n - 2)),
            value: "1".into(),
            when: vec![],
            respell: None,
        });
        validate(Op::AddAxis {
            name: "axe".into(),
            values: vec![name.clone()],
            under_dark: false,
        });
        validate(Op::SetToken {
            name: name.clone(),
            when: vec![],
            value: "".into(),
            comment: Some("bad".into()),
            at: None,
        });
    }
    for n in [31, 32, 33] {
        let value = format!("{}1{}", "f(".repeat(n), ")".repeat(n));
        for v in [&value, &format!("\"{value}\""), &format!("{value}\na")] {
            validate(Op::SetDial {
                name: "zoom".into(),
                value: v.clone(),
            });
        }
    }
    for n in [0, 1, 2, 8, 9, 16] {
        let mut when: Vec<_> = (0..n).map(|i| (format!("x{i}"), "a".into())).collect();
        validate(Op::UnsetTokenWhen {
            name: "a".into(),
            when: when.clone(),
        });
        when.extend([("?".into(), "".into()), ("?".into(), "v".into())]);
        validate(Op::SetToken {
            name: "a".into(),
            when: when.clone(),
            value: "".into(),
            at: None,
            comment: Some("oops".into()),
        });
        validate(Op::SetParam {
            name: "Card.x".into(),
            when,
            value: "".into(),
            respell: Some("bad".into()),
        });
    }
    for v in ["", "\r", "\r\r", "a\rb", "\n", "a\r", "\r\n"] {
        validate(Op::Restore {
            line: 0,
            remove: u32::MAX,
            lines: vec![v.into()],
            newline: false,
        });
    }
    for v in ["", "/", "//", "//\r", "//\n", "// ok", "//\u{7f}"] {
        validate(Op::SetToken {
            name: "x".into(),
            when: vec![],
            value: "".into(),
            at: None,
            comment: Some(v.into()),
        });
        validate(add(
            None,
            "1",
            vec![],
            vec![(vec![], "1".into(), Some(v.into()))],
            Some("?".into()),
        ));
    }
    for v in [
        "x=\"q\\z\"",
        "x=\"q\\n\"",
        "k=a=b",
        "k=//",
        "a=b c=d",
        "x=\n",
        "a",
        "=",
        "",
        "x=",
    ] {
        validate(add(
            None,
            "1",
            vec![v.into()],
            vec![(vec![], "".into(), None)],
            Some("?".into()),
        ));
    }
    for v in [
        "",
        "x",
        "x in a..b",
        " x=y",
        " x= ",
        "'//'",
        "a // x",
        "1\r",
        "a\u{2003}in\u{2003}b",
    ] {
        validate(Op::SetDial {
            name: "zoom".into(),
            value: v.into(),
        });
    }
    for v in [
        "",
        "bad..name",
        "-exact-",
        "-exact-ink",
        "Card.x",
        "app.contract#Card.x",
    ] {
        validate(Op::UnsetParam {
            name: v.into(),
            when: vec![],
            respell: Some("bad".into()),
        });
        validate(Op::AddAxisValue {
            axis: "x".into(),
            value: v.into(),
            before: Some("?".into()),
        });
        validate(Op::AddAxis {
            name: "x".into(),
            values: vec![v.into(), v.into()],
            under_dark: false,
        });
        validate(Op::RenameToken {
            from: v.into(),
            to: ".".into(),
        });
    }
    let source = "forma p568\n\nparams\n  Card.gap = 2px // test\n\ntheme\n  ink = 3px\n";
    let ops = [add(
        None,
        "☃",
        vec!["a=b".into()],
        vec![(vec![], "☃".into(), None)],
        None,
    )];
    let text = crate::edit::stepped(source, &ops, &Vocab::default()).unwrap();
    let mut row = vec![1, 2];
    string(&mut row, source);
    blob(&mut row, &packet(&ops));
    blob(&mut row, &[]);
    string(&mut row, &text);
    blob(&mut row, &[]);
    blob(&mut row, &[]);
    emit(&row);
    seeded();
}

fn role_vocab() -> Vocab {
    let role = |name: &str, system: bool| crate::Role {
        name: name.into(),
        system,
        fallback: Default::default(),
        accent: false,
    };
    Vocab {
        roles: vec![role("label", false), role("Highlight", true), role("LABEL", false)],
        ..Default::default()
    }
}

// One apply or undo the K replay settles in one call: the same row and
// the same eligibility as the harvest's record().
fn applied(src: &str, ops: &[Op], v: &Vocab, mode: u8, answer: &Result<crate::Edited, Vec<Diagnostic>>) {
    let mut row = vec![1, mode];
    string(&mut row, src);
    blob(&mut row, &packet(ops));
    blob(&mut row, &role_table(v));
    let mut inv = vec![];
    let (output, err, eligible) = match answer {
        Ok(changed) => {
            for op in &changed.inverse {
                let Op::Restore { line, remove, newline, lines } = op else { unreachable!() };
                put(&mut inv, *line);
                put(&mut inv, *remove);
                put(&mut inv, *newline as u32);
                put(&mut inv, lines.len() as u32);
                for s in lines {
                    string(&mut inv, s);
                }
            }
            (changed.text.as_str(), vec![], changed.inverse.len() == 1)
        }
        Err(d) => {
            let local = errors(d).is_some()
                && (matches!(d[0].id, "forma-edit" | "forma-value-size" | "forma-value-depth")
                    || crate::parse(src).is_err())
                && !d[0].message.contains("change what a value folds to");
            ("", errors(d).unwrap_or_default(), local)
        }
    };
    string(&mut row, output);
    blob(&mut row, &inv);
    blob(&mut row, &err);
    if eligible && row.len() < 12000 {
        emit(&row);
    }
}

// A batch mode's answer, settled by K alone: 0 none, 1 text and the
// count of operations taken, 2 a refusal.
fn batched(src: &str, ops: &[Op], v: &Vocab, mode: u8, kind: u32, text: &str, count: usize, err: &[u8]) {
    let mut row = vec![6, mode];
    string(&mut row, src);
    blob(&mut row, &packet(ops));
    blob(&mut row, &role_table(v));
    put(&mut row, kind);
    string(&mut row, text);
    put(&mut row, count as u32);
    blob(&mut row, err);
    if row.len() < 12000 {
        emit(&row);
    }
}

fn seeded() {
    let plain = Vocab::default();
    let roles = role_vocab();
    let mut seed = 20261215u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    // Single operations and inverses on generated designs.
    for i in 1..=600u32 {
        let r = next();
        let v = if r & 8 != 0 { &roles } else { &plain };
        let src = crate::generated_source(r, i);
        let op = crate::generated_op(next(), i);
        applied(&src, std::slice::from_ref(&op), v, 0, &crate::apply(&src, &op, v));
        if let Op::Restore { .. } = op {
            applied(&src, std::slice::from_ref(&op), v, 1, &crate::undo(&src, &[op.clone()], v));
        }
    }
    // Runs of token and dial writes and new tokens, as import batches them,
    // on a design that has every target, so most runs are accepted.
    let names = ["ink", "bg", "last", "label", "-exact-label", "LABEL", "Highlight", "new", "fresh", "ink"];
    let values = ["#abc", "#aaa", "1px", "ink", "#123456", "bg", "x // y", "f((a))"];
    for i in 1..=400u32 {
        let r = next();
        let v = if r & 8 != 0 { &roles } else { &plain };
        let mut src = String::from("forma p\n\ndials\n  zoom: number = 1 in 0..2\n  wide: number = 2\n\naxes\n  tone = light | dark\n\ntheme\n  ink = #123456\n    when tone=dark: #abc\n  bg = ink\n");
        if r & 16 != 0 {
            src.push('\n');
        }
        src.push_str(["  label = #abc\n  -exact-label = #def\n", "  label = #abc\n  -exact-label = #def\n  LABEL = #bbb\n  Highlight = #000\n", "  Highlight = #000\n", ""][(r >> 5) as usize % 4]);
        src.push_str("  last = #fff\n");
        if r & 128 != 0 {
            src.push_str("\nexports\n  ink\n");
        }
        if r & 256 != 0 {
            src = src.replace('\n', "\r\n");
        }
        if r & 512 != 0 {
            src.pop();
        }
        // 0 writes only, 1 new tokens only, 2 both, 3 anything.
        let shape = (r >> 13) % 4;
        let len = if shape == 2 { 4 + (r >> 10) as usize % 5 } else { 1 + (r >> 10) as usize % 6 };
        let mut ops = vec![];
        for _ in 0..len {
            let q = next();
            let bad = (q >> 28) == 0;
            // The first three are in every design, the next four in some.
            let name = names[(q >> 4) as usize % if bad || shape == 3 { names.len() } else if q & 2 != 0 { 3 } else { 7 }].to_string();
            let value = values[(q >> 9) as usize % if bad { values.len() } else { 6 }].to_string();
            let when = match (q >> 13) % 5 {
                0 => vec![("tone".into(), "dark".into())],
                1 => vec![("tone".into(), "light".into())],
                _ => vec![],
            };
            let pick = match shape {
                0 => [0, 0, 0, 6][(q >> 16) as usize % 4],
                1 => 8,
                2 => [0, 0, 6, 8, 8][(q >> 16) as usize % 5],
                _ => (q >> 16) % 16,
            };
            ops.push(match pick {
                0..=5 => Op::SetToken { name, when, value, at: None, comment: None },
                6 | 7 => Op::SetDial { name: ["zoom", "wide", "zoom", "gone"][(q >> 20) as usize % if bad { 4 } else { 3 }].into(), value: ["3", "1", "0.5", "x"][(q >> 22) as usize % 4].into() },
                8..=13 => Op::AddToken {
                    name: ["new", "fresh", "n3", "n4", "n5", "label", "ink", "new"][(q >> 20) as usize % if bad { 8 } else { 5 }].into(),
                    kind: None,
                    value: value.clone(),
                    meta: vec![],
                    whens: if !when.is_empty() || bad { vec![(when, value, None)] } else { vec![] },
                    comment: None,
                    before: (bad && q & 8 != 0).then(|| "ink".into()),
                },
                14 if q & 1 != 0 => Op::RemoveToken { name },
                14 => Op::Restore { line: 1 + q % 9, remove: (q >> 3) % 2, lines: vec![value], newline: true },
                _ => Op::UnsetTokenWhen { name, when },
            });
        }
        let opt = |x: Option<(String, usize)>| match x {
            Some((t, n)) => (1, t, n),
            None => (0, String::new(), 0),
        };
        let res = |x: Result<String, Vec<Diagnostic>>| match x {
            Ok(t) => (1, t, ops.len(), vec![]),
            Err(d) => (2, String::new(), 0, errors(&d).unwrap_or_default()),
        };
        for (mode, answer) in [(2, crate::edit::stepped(&src, &ops, v)), (3, crate::edit::stepped_all(&src, &ops, v))] {
            let (kind, text, count, err) = res(answer);
            if kind != 2 || !err.is_empty() {
                batched(&src, &ops, v, mode, kind, &text, count, &err);
            }
        }
        for (mode, answer) in [
            (4, crate::edit::batch::stepped(&src, &ops, v).map(|t| (t, 0))),
            (5, crate::edit::batch::added(&src, &ops, v)),
            (6, crate::edit::batch::mixed(&src, &ops, v).map(|t| (t, 0))),
        ] {
            let (kind, text, count) = opt(answer);
            batched(&src, &ops, v, mode, kind, &text, count, &[]);
        }
    }
}

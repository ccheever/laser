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
}

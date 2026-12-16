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
    targeted();
    boundaries();
    malformed();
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
// A refusal K words itself: its own edit refusals and size limits, or
// a source that does not parse. Not the rename's typed comparison.
fn local(src: &str, d: &[Diagnostic]) -> bool {
    errors(d).is_some()
        && (matches!(d[0].id, "forma-edit" | "forma-value-size" | "forma-value-depth") || crate::parse(src).is_err())
        && !d[0].message.contains("change what a value folds to")
}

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
        Err(d) => ("", errors(d).unwrap_or_default(), local(src, d)),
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
    for _ in 1..=400u32 {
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


fn vocab_of(roles: &[(&str, bool)]) -> Vocab {
    Vocab {
        roles: roles
            .iter()
            .map(|(name, system)| crate::Role {
                name: (*name).into(),
                system: *system,
                fallback: Default::default(),
                accent: false,
            })
            .collect(),
        ..Default::default()
    }
}

// One operation checked (mode 0, when the harvest's rule admits it) and
// unchecked (mode 2), so a refusal the checker adds cannot hide it.
fn both(src: &str, ops: &[Op], v: &Vocab) {
    if ops.len() == 1 {
        applied(src, ops, v, 0, &crate::apply(src, &ops[0], v));
    } else {
        checked(src, ops, v);
    }
    // A refusal is K's to word when applied() would replay it; the
    // rename's typed comparison and the checker stay with the host.
    let (kind, text, err) = match crate::edit::stepped(src, ops, v) {
        Ok(t) => (1, t, vec![]),
        Err(d) if local(src, &d) => (2, String::new(), errors(&d).unwrap_or_default()),
        Err(_) => (2, String::new(), vec![]),
    };
    if kind == 1 || !err.is_empty() {
        batched(src, ops, v, 2, kind, &text, ops.len(), &err);
    }
}

// A checked batch over every segment: its text, or a refusal that K
// words itself (the checker's own refusals stay with Rust).
fn checked(src: &str, ops: &[Op], v: &Vocab) {
    match crate::apply_all(src, ops, v) {
        Ok(e) => batched(src, ops, v, 0, 1, &e.text, ops.len(), &[]),
        Err(d) => {
            let local = matches!(d[0].id, "forma-edit" | "forma-value-size" | "forma-value-depth")
                && !d[0].message.contains("change what a value folds to");
            if let (true, Some(e)) = (local, errors(&d)) {
                batched(src, ops, v, 0, 2, "", 0, &e);
            }
        }
    }
}

// Rust's batch functions on one list: modes 4, 5 and 6.
fn speculative(src: &str, ops: &[Op], v: &Vocab) {
    let some = |x: Option<(String, usize)>| x.map_or((0, String::new(), 0), |(t, n)| (1, t, n));
    for (mode, answer) in [
        (4, crate::edit::batch::stepped(src, ops, v).map(|t| (t, 0))),
        (5, crate::edit::batch::added(src, ops, v)),
        (6, crate::edit::batch::mixed(src, ops, v).map(|t| (t, 0))),
    ] {
        let (kind, text, count) = some(answer);
        batched(src, ops, v, mode, kind, &text, count, &[]);
    }
}

fn targeted() {
    let plain = Vocab::default();
    let roles = vocab_of(&[("label", false), ("LABEL", false), ("Highlight", true), ("éclair", false)]);
    let set = |name: &str, value: &str, when: &[(&str, &str)]| Op::SetToken {
        name: name.into(),
        when: when.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
        value: value.into(),
        at: None,
        comment: None,
    };
    let add = |name: &str, whens: bool| Op::AddToken {
        name: name.into(),
        kind: None,
        value: "#123".into(),
        meta: vec![],
        whens: if whens { vec![(vec![("tone".into(), "dark".into())], "#456".into(), None)] } else { vec![] },
        comment: None,
        before: None,
    };
    // Role keys: two schema rows of one spelling up to case, a system
    // row, and names on each side of the `-exact-` prefix.
    let list = vec![("label".to_string(), false), ("LABEL".to_string(), false), ("Highlight".to_string(), true), ("".to_string(), false)];
    let table = role_bytes(list.iter().map(|(s, b)| (s.as_str(), *b)));
    for name in ["label", "LaBeL", "LABEL", "-exact-label", "-EXACT-LABEL", "highlight", "-exact-highlight", "-exact-", "-exac", "x", ""] {
        let mut row = vec![0];
        blob(&mut row, &table);
        string(&mut row, name);
        let selected = crate::edit::role_key(&list, name);
        put(&mut row, list.iter().position(|(s, _)| Some(s) == selected.as_ref()).map_or(u32::MAX, |n| n as u32));
        emit(&row);
    }
    // Lookups by exact name, by role and missing, with their refusal.
    for (src, v) in [
        ("forma p\n\ntheme\n  ink = #fff\n  LABEL = #abc\n  -exact-label = #def\n  Highlight = #000\n", &roles),
        ("forma p\n\ntheme\n  ink = #fff\n", &plain),
    ] {
        let design = crate::parse(src).unwrap();
        let pairs: Vec<(String, bool)> = v.roles.iter().map(|r| (r.name.clone(), r.system)).collect();
        let mut names = vec![];
        for t in &design.tokens {
            string(&mut names, &t.name.value);
        }
        for q in ["ink", "label", "-exact-label", "LABEL", "highlight", "Highlight", "gone", "", "-exact-gone"] {
            let mut row = vec![7];
            blob(&mut row, &names);
            blob(&mut row, &role_bytes(pairs.iter().map(|(s, b)| (s.as_str(), *b))));
            string(&mut row, q);
            match crate::edit::token_index(&design, &pairs, q) {
                Ok(i) => {
                    put(&mut row, 0);
                    put(&mut row, i as u32);
                }
                Err(d) => {
                    put(&mut row, 1);
                    blob(&mut row, &errors(&d).unwrap());
                }
            }
            emit(&row);
        }
    }
    // Names past the 1024 bytes a diagnostic keeps: K reads such a name
    // in parts and words its refusal from the first 1024 bytes and the
    // length. The cut lands inside a two-byte scalar or beside one.
    let e700 = "é".repeat(700);
    let long_roles = vec![(format!("{e700}Q"), false), ("Z".repeat(1500), true), ("z".repeat(1500), false), ("label".to_string(), false)];
    let long_table = role_bytes(long_roles.iter().map(|(s, b)| (s.as_str(), *b)));
    let long_names = [
        format!("-EXACT-{e700}q"), format!("-exact-{e700}"), "z".repeat(1500), "Z".repeat(1499), format!("-exact-{}", "z".repeat(1500)),
        format!("-exact-{}", "Z".repeat(1500)), e700.clone(), format!("x{e700}"), format!("ink{}", " ".repeat(2000)), "-exact-label".into(),
    ];
    for name in &long_names {
        let mut row = vec![0];
        blob(&mut row, &long_table);
        string(&mut row, name);
        let selected = crate::edit::role_key(&long_roles, name);
        put(&mut row, long_roles.iter().position(|(s, _)| Some(s) == selected.as_ref()).map_or(u32::MAX, |n| n as u32));
        emit(&row);
    }
    let (e700q, z1500) = (format!("{e700}Q"), "z".repeat(1500));
    let long_vocab = vocab_of(&[(e700q.as_str(), false), (z1500.as_str(), false), ("label", false)]);
    let long_pairs: Vec<(String, bool)> = long_vocab.roles.iter().map(|r| (r.name.clone(), r.system)).collect();
    for src in ["forma p\n\ntheme\n  ink = #fff\n  label = #000\n".to_string(), format!("forma p\n\ntheme\n  ink = #fff\n  {} = #000\n  -exact-{} = #111\n", "q".repeat(1200), "Z".repeat(1500))] {
        let Ok(design) = crate::parse(&src) else { continue };
        let mut names = vec![];
        for t in &design.tokens {
            string(&mut names, &t.name.value);
        }
        let mut queries = long_names.to_vec();
        queries.extend(["q".repeat(1200), "q".repeat(1201), "z".repeat(1500), format!("-exact-{}", "z".repeat(1500)), format!("{}é", "q".repeat(970))]);
        // After `dial:` or `token:` a name is matched exactly, never by
        // ASCII case (audit sweep, wide.lsrk).
        queries.extend(["token:INK".into(), "token:Ink".into(), "dial:INK".into(), format!("token:{}", "Q".repeat(1200)), format!("token:{}Q", "q".repeat(1199)), "INK".into(), "LABEL".into()]);
        for q in &queries {
            let mut row = vec![7];
            blob(&mut row, &names);
            blob(&mut row, &role_bytes(long_pairs.iter().map(|(s, b)| (s.as_str(), *b))));
            string(&mut row, q);
            match crate::edit::token_index(&design, &long_pairs, q) {
                Ok(i) => {
                    put(&mut row, 0);
                    put(&mut row, i as u32);
                }
                Err(d) => {
                    put(&mut row, 1);
                    blob(&mut row, &errors(&d).unwrap());
                }
            }
            emit(&row);
        }
        let Ok(index) = crate::EditNames::parse(&src, &long_vocab) else { continue };
        for q in queries.iter().cloned().chain([format!("dial:{e700}"), format!("token:{e700}"), format!("token:x{e700}"), format!("dial:{}", "q".repeat(1200)), format!("token:{}", "q".repeat(1200))]) {
            let mut b = vec![2];
            string(&mut b, &src);
            blob(&mut b, &role_table(&long_vocab));
            string(&mut b, &q);
            string(&mut b, "1");
            match index.resolve(&q) {
                Err(d) => {
                    put(&mut b, 0);
                    blob(&mut b, &errors(&d).unwrap());
                }
                Ok(r) => {
                    put(&mut b, r.name.line);
                    put(&mut b, r.name.col);
                    string(&mut b, &r.name.value);
                    put(&mut b, r.is_dial() as u32);
                    match r.set("1") {
                        Ok(Op::SetToken { .. }) => put(&mut b, 1),
                        Ok(Op::SetDial { .. }) => put(&mut b, 0),
                        Err(d) => {
                            put(&mut b, 2);
                            blob(&mut b, &errors(&d).unwrap());
                        }
                        _ => unreachable!(),
                    }
                }
            }
            emit(&b);
        }
    }
    // A long name declared twice, as a dial and as a token: the list of
    // places is cut inside the quoted name.
    for n in [1000, 1100, 1500] {
        let name = "a".repeat(n);
        let src = format!("forma p\n\ndials\n  {name}: number = 1\n\ntheme\n  {name} = #111111\n");
        let Ok(index) = crate::EditNames::parse(&src, &plain) else { continue };
        for q in [name.clone(), format!("{name}b"), format!("dial:{name}")] {
            let mut b = vec![2];
            string(&mut b, &src);
            blob(&mut b, &role_table(&plain));
            string(&mut b, &q);
            string(&mut b, "inherit");
            match index.resolve(&q) {
                Err(d) => {
                    put(&mut b, 0);
                    blob(&mut b, &errors(&d).unwrap());
                }
                Ok(r) => {
                    put(&mut b, r.name.line);
                    put(&mut b, r.name.col);
                    string(&mut b, &r.name.value);
                    put(&mut b, r.is_dial() as u32);
                    match r.set("inherit") {
                        Ok(Op::SetToken { .. }) => put(&mut b, 1),
                        Ok(Op::SetDial { .. }) => put(&mut b, 0),
                        Err(d) => {
                            put(&mut b, 2);
                            blob(&mut b, &errors(&d).unwrap());
                        }
                        _ => unreachable!(),
                    }
                }
            }
            emit(&b);
        }
    }
    // Ambiguity long enough to be cut: the cut lands on each byte of the
    // locations, multibyte role spellings included.
    for (k, pad, name) in (2..48).flat_map(|k| [(k, 0, "ab"), (k, 1, "-exact-éclair"), (k, 3, "-exact-éclair"), (k, 2, "label")]) {
        let mut src = String::from("forma p\n");
        for _ in 0..pad {
            src.push_str("// pad\n");
        }
        src.push_str("\ndials\n");
        src.push_str(&format!("  {name}: number = 1\n"));
        src.push_str("\ntheme\n");
        for _ in 0..k {
            src.push_str(&format!("  {name} = #111111\n"));
        }
        let Ok(index) = crate::EditNames::parse(&src, &roles) else { continue };
        for q in [name, "token:-exact-éclair", "token:ab"] {
            let mut b = vec![2];
            string(&mut b, &src);
            blob(&mut b, &role_table(&roles));
            string(&mut b, q);
            string(&mut b, "1");
            match index.resolve(q) {
                Err(d) => {
                    put(&mut b, 0);
                    blob(&mut b, &errors(&d).unwrap());
                }
                Ok(r) => {
                    put(&mut b, r.name.line);
                    put(&mut b, r.name.col);
                    string(&mut b, &r.name.value);
                    put(&mut b, r.is_dial() as u32);
                    match r.set("1") {
                        Ok(Op::SetToken { .. }) => put(&mut b, 1),
                        Ok(Op::SetDial { .. }) => put(&mut b, 0),
                        Err(d) => {
                            put(&mut b, 2);
                            blob(&mut b, &errors(&d).unwrap());
                        }
                        _ => unreachable!(),
                    }
                }
            }
            if b.len() < 12000 {
                emit(&b);
            }
        }
    }
    // A closing parenthesis with nothing open, then nesting past 32.
    for v in [")", "a)", "))(", &format!("){}", "(".repeat(33)), &format!("){}", "(".repeat(32))] {
        validate(Op::SetDial { name: "zoom".into(), value: v.to_string() });
    }
    // Parentheses inside single quotes do not nest, as inside double
    // quotes (audit F2); a quote of the other kind does not close one.
    for n in [32, 33, 40] {
        let open = "(".repeat(n);
        for v in [format!("'{open}'"), format!("'{open}"), format!("\"{open}'\""), format!("'\"'{open}"), format!("'a'{open}")] {
            validate(Op::SetDial { name: "zoom".into(), value: v.clone() });
            let set = Op::SetToken { name: "ink".into(), when: vec![], value: v, at: None, comment: None };
            both("forma p\n\ntheme\n  ink = #fff\n", &[set], &plain);
        }
    }
    // A first line that is a bare `\r` sets the line ending for every
    // line written (audit F3), and a first line of `\r` after text.
    let add_bg = Op::AddToken { name: "bg".into(), kind: None, value: "#000".into(), meta: vec![], whens: vec![], comment: None, before: None };
    for src in ["\r\nforma p\r\n\r\ntheme\r\n  ink = #fff\r\n", "\r\nforma p\n\ntheme\n  ink = #fff\n", "\nforma p\r\n\r\ntheme\r\n  ink = #fff\r\n", "x\r\nforma p\n\ntheme\n  ink = #fff\n", "\r\r\nforma p\n\ntheme\n  ink = #fff\n"] {
        both(src, &[add_bg.clone()], &plain);
        both(src, &[add("fresh", true), add_bg.clone()], &plain);
        both(src, &[set("ink", "#000", &[])], &plain);
    }
    // Dials and axes are identifiers; a token's name is not one.
    for n in ["a.b", "a", "-exact-label"] {
        validate(Op::SetDial { name: n.into(), value: "1".into() });
        validate(Op::AddAxisValue { axis: n.into(), value: "x".into(), before: None });
        validate(Op::RemoveAxisValue { axis: n.into(), value: "x".into() });
        validate(Op::AddAxis { name: n.into(), values: vec!["x".into()], under_dark: false });
    }
    // Each value of a new axis, and the value before which one lands.
    for values in [vec!["a", "b c"], vec!["a", "b", ""], vec!["a", "b"]] {
        validate(Op::AddAxis { name: "x".into(), values: values.iter().map(|s| s.to_string()).collect(), under_dark: false });
    }
    for before in [None, Some("b c"), Some("b")] {
        validate(Op::AddAxisValue { axis: "x".into(), value: "a".into(), before: before.map(String::from) });
    }
    let base = "forma p\n\ndials\n  zoom: number = 1 in 0..2\n\naxes\n  tone = light | dark\n\ntheme\n  top = #111\n  ink = #123456\n    when tone=dark: #abc\n  bg = ink\n  label = #abc\n  last = #fff\n";
    // A dial write names a dial, never a token by its role.
    for op in [Op::SetDial { name: "label".into(), value: "1".into() }, Op::SetDial { name: "LABEL".into(), value: "1".into() }] {
        both(base, &[op], &roles);
    }
    // Removing a token next to a blank line keeps one blank between blocks.
    for src in [
        "forma p\n\ntheme\n  ink = #fff\n  bg = #aaa\n\nexports\n  ink\n",
        "forma p\n\ntheme\n  bg = #aaa\n\n  ink = #fff\n",
        "forma p\n\ntheme\n  ink = #fff\n\n  bg = #aaa\n  last = #000\n",
        "forma p\n\ntheme\n  ink = #fff\n  bg = #aaa\n\n",
        "forma p\n\ntheme\n  bg = #aaa\n",
    ] {
        both(src, &[Op::RemoveToken { name: "bg".into() }], &plain);
    }
    // New axes: indent of the axes rows, a design ending in a comment.
    for src in [
        "forma p\n\naxes\n   size = s | l\n\ntheme\n  ink = #fff\n    when size=s: #000\n",
        "forma p\n// note",
        "forma p\n// note\n",
        "forma p\n// a\n// b\n\ntheme\n  ink = #fff\n",
        "forma p\n\ntheme\n  ink = #fff\n",
    ] {
        both(src, &[Op::AddAxis { name: "tone".into(), values: vec!["light".into(), "dark".into()], under_dark: false }], &plain);
    }
    // Params: the last one unset takes its block and one blank with it.
    let unset = |n: &str| Op::UnsetParam { name: n.into(), when: vec![], respell: None };
    let setp = |n: &str| Op::SetParam { name: n.into(), when: vec![], value: "4px".into(), respell: None };
    for src in [
        "forma p\n\nparams\n  Card.gap = 2px\n\ntheme\n  ink = #fff\n",
        "forma p\n\ntheme\n  ink = #fff\n\nparams\n  Card.gap = 2px\n\n",
        "forma p\n\ntheme\n  ink = #fff\n\nparams\n  Card.gap = 2px\n",
        "forma p\n\nparams\n  Card.gap = 2px\n    when tone=dark: 3px\n\ntheme\n  ink = #fff\n",
        "forma p\n\nparams\n  Card.gap = 2px\n   Card.pad = 1px\n\ntheme\n  ink = #fff\n",
        "forma p\n\nparams\n    Card.gap = 2px\n  Card.pad = 1px\n",
    ] {
        both(src, &[unset("Card.gap")], &plain);
        both(src, &[setp("Card.new")], &plain);
    }
    // Renames through `pair=` lists: plain, quoted, escaped, untouched.
    for meta in ["pair=ink", "pair=\"a b,ink\"", "pair=\"\"", "pair=\"a, b\"", "pair=\"q\\\"x,ink\"", "pair=\"q\\\\,ink\"", "pa=ink", "pair=", "k=ink pair=ink", "pair=a,b", "pair=ink,ink"] {
        let src = format!("forma p\n\ntheme\n  ink = #fff\n  bg = ink  {meta}\n");
        both(&src, &[Op::RenameToken { from: "ink".into(), to: "fresh".into() }], &plain);
    }
    // A component param's `when` line keeps a word that names a token.
    for src in [
        "forma p\n\ntheme\n  ink = #fff\n\ncomponent Card\n  pad = ink\n    when tone=dark: ink\n",
        "forma p\n\naxes\n  tone = light | dark\n\ntheme\n  ink = #fff\n    when tone=dark: ink\n\nparams\n  Card.gap = ink\n    when tone=dark: ink\n",
    ] {
        both(src, &[Op::RenameToken { from: "ink".into(), to: "fresh".into() }], &plain);
    }
    // Batches: empty, a restore after new tokens, roles on each side,
    // a value giving an early token its first `when` line.
    let empty: [Op; 0] = [];
    let restore = Op::Restore { line: 1, remove: 0, lines: vec!["// x".into()], newline: true };
    for (ops, v) in [
        (empty.to_vec(), &plain),
        (vec![add("n1", false), add("n2", false), restore.clone()], &plain),
        (vec![add("n1", false), restore.clone(), add("n2", false)], &plain),
        (vec![add("Highlight", false), add("n2", false), set("ink", "#000", &[]), set("bg", "#111", &[])], &roles),
        (vec![add("Highlight", false), add("n2", false), set("ink", "#000", &[]), set("-exact-highlight", "#111", &[])], &roles),
        (vec![add("éclair", false), add("n2", false), set("ink", "#000", &[]), set("label", "#111", &[])], &roles),
        (vec![add("n1", false), add("éclair", false), set("label", "#000", &[]), set("bg", "#111", &[])], &roles),
        (vec![add("n1", true), add("n2", false), set("top", "#000", &[("tone", "dark")]), set("bg", "#111", &[])], &plain),
        (vec![add("n1", true), add("n2", false), set("bg", "#000", &[("tone", "dark")]), set("top", "#111", &[])], &plain),
        (vec![add("n1", false), add("n2", false), set("top", "#000", &[("tone", "dark")]), set("bg", "#111", &[])], &plain),
        (vec![add("n1", true), add("n2", true), set("ink", "#000", &[("tone", "light")]), set("top", "#111", &[("tone", "dark")])], &plain),
        (vec![set("top", "#000", &[("tone", "dark")]), set("bg", "#111", &[]), add("n1", true), add("n2", false)], &plain),
        (vec![Op::SetDial { name: "zoom".into(), value: "x=y z".into() }, Op::SetDial { name: "zoom".into(), value: "2".into() }], &plain),
        (vec![Op::SetDial { name: "zoom".into(), value: "x=y z".into() }, Op::SetDial { name: "zoom".into(), value: "2".into() }, set("bg", "#000", &[])], &plain),
        (vec![set("bg", "#000", &[]), set("ink", "x=y z", &[]), set("ink", "#111", &[])], &plain),
    ] {
        speculative(base, &ops, v);
        both(base, &ops, v);
        let (kind, text, err) = match crate::edit::stepped_all(base, &ops, v) {
            Ok(t) => (1, t, vec![]),
            Err(d) if local(base, &d) => (2, String::new(), errors(&d).unwrap_or_default()),
            Err(_) => (2, String::new(), vec![]),
        };
        if kind == 1 || !err.is_empty() {
            batched(base, &ops, v, 3, kind, &text, ops.len(), &err);
        }
    }
}

// Packets no Rust value makes: each field that names text or a list
// points past the end, each count overruns, each flag is 2, the tag is
// 12, and each text holds invalid UTF-8. Every one is refused before any
// edit; the untouched packet is accepted.
fn malformed() {
    let full = |tag: u32| -> Op {
        let when = vec![("tone".to_string(), "dark".to_string()), ("size".into(), "s".into())];
        match tag {
            1 => Op::SetToken { name: "ink".into(), when, value: "#fff".into(), at: Some(0), comment: Some("// c".into()) },
            2 => Op::UnsetTokenWhen { name: "ink".into(), when },
            3 => Op::AddToken {
                name: "new".into(),
                kind: Some("color".into()),
                value: "#fff".into(),
                meta: vec!["a=b".into(), "c=d".into()],
                whens: vec![(when.clone(), "#000".into(), Some("// w".into())), (vec![("x".into(), "y".into())], "#111".into(), None)],
                comment: Some("// c".into()),
                before: Some("ink".into()),
            },
            6 => Op::SetParam { name: "Card.gap".into(), when, value: "1px".into(), respell: Some("Card.pad".into()) },
            7 => Op::UnsetParam { name: "Card.gap".into(), when, respell: Some("Card.pad".into()) },
            8 => Op::AddAxisValue { axis: "tone".into(), value: "x".into(), before: Some("dark".into()) },
            10 => Op::AddAxis { name: "tone".into(), values: vec!["a".into(), "b".into()], under_dark: true },
            11 => Op::Restore { line: 1, remove: 0, lines: vec!["a".into(), "b".into()], newline: true },
            _ => unreachable!(),
        }
    };
    let word = |p: &[u8], at: usize| u32::from_le_bytes(p[at..at + 4].try_into().unwrap()) as usize;
    let row = |p: &[u8], ok: bool| {
        let mut r = vec![8, ok as u8];
        blob(&mut r, p);
        emit(&r);
    };
    // Fields by index: 1 name, 2 when pairs, 3 value, 5 comment, 6 kind,
    // 7 meta, 8 whens, 9 before, 10 respell, 11 values, 15 lines.
    let fields: &[(u32, &[usize], &[usize], &[usize], &[usize])] = &[
        // tag, texts, optional texts, string lists, pair lists
        (1, &[1, 3], &[5], &[], &[2]),
        (2, &[1], &[], &[], &[2]),
        (3, &[1, 3], &[5, 6, 9], &[7], &[]),
        (6, &[1, 3], &[10], &[], &[2]),
        (7, &[1], &[10], &[], &[2]),
        (8, &[1, 3], &[9], &[], &[]),
        (10, &[1], &[], &[11], &[]),
        (11, &[], &[], &[15], &[]),
    ];
    for &(tag, texts, optional, lists, pairs) in fields {
        let p = packet(&[full(tag)]);
        let field = |j: usize| 4 + 4 * j;
        row(&p, true);
        let set = |at: usize, v: u32| {
            let mut q = p.clone();
            q[at..at + 4].copy_from_slice(&v.to_le_bytes());
            q
        };
        for &j in texts.iter().chain(optional) {
            let id = word(&p, field(j));
            row(&set(field(j), (p.len() - 2) as u32), false);
            row(&set(field(j), p.len() as u32), false);
            // Its length one past the end, then exactly to the end.
            row(&set(id, (p.len() - id - 3) as u32), false);
            let mut q = p.clone();
            q[id + 4] = 0xff;
            row(&q, false);
        }
        for &j in lists.iter().chain(pairs) {
            let list = word(&p, field(j));
            row(&set(field(j), (p.len() - 2) as u32), false);
            let n = word(&p, list);
            row(&set(list, ((p.len() - list - 4) / 4 + 1) as u32), false);
            for i in 0..n {
                let item = word(&p, list + 4 + 4 * i);
                row(&set(list + 4 + 4 * i, (p.len() - 2) as u32), false);
                if pairs.contains(&j) {
                    row(&set(list + 4 + 4 * i, (p.len() - 7) as u32), false);
                    row(&set(item, (p.len() - 2) as u32), false);
                    row(&set(item + 4, (p.len() - 2) as u32), false);
                } else {
                    row(&set(item, (p.len() - item - 3) as u32), false);
                }
            }
        }
        if tag == 3 {
            let list = word(&p, field(8));
            row(&set(field(8), (p.len() - 2) as u32), false);
            row(&set(list, ((p.len() - list - 4) / 4 + 1) as u32), false);
            for i in 0..word(&p, list) {
                let item = word(&p, list + 4 + 4 * i);
                row(&set(list + 4 + 4 * i, (p.len() - 11) as u32), false);
                for k in 0..3 {
                    row(&set(item + 4 * k, (p.len() - 2) as u32), false);
                }
                let conds = word(&p, item);
                row(&set(conds, ((p.len() - conds - 4) / 4 + 1) as u32), false);
            }
        }
        if tag == 10 {
            row(&set(field(12), 2), false);
            row(&set(field(12), 0), true);
        }
        if tag == 11 {
            row(&set(field(16), 2), false);
            row(&set(field(16), 0), true);
        }
        row(&set(field(0), 12), false);
    }
    // A count past the records, and a packet shorter than its count.
    let p = packet(&[full(1)]);
    let mut q = p.clone();
    q[..4].copy_from_slice(&2u32.to_le_bytes());
    row(&q, false);
    row(&p[..3], false);
}

// Survivors of the kmutate audit, each answered by Rust: a message of
// exactly the 1,024 bytes Rust keeps whole, pair lists a rename leaves
// alone and words that only end like a pair list, params blocks with
// and without blank lines around them, uneven params indents, and a set
// that names a token an earlier add in the same list declares.
fn boundaries() {
    let plain = Vocab::default();
    let roles = vocab_of(&[("label", false), ("LABEL", false), ("Highlight", true)]);
    for m in 1..40usize {
        let name: String = "q".repeat(m);
        for k in 2..60 {
            for pad in 0..12 {
                let mut src = String::from("forma p\n");
                for _ in 0..pad {
                    src.push_str("// pad\n");
                }
                src.push_str(&format!("\ndials\n  {name}: number = 1\n\ntheme\n"));
                for _ in 0..k {
                    src.push_str(&format!("  {name} = #111111\n"));
                }
                let Ok(index) = crate::EditNames::parse(&src, &plain) else { continue };
                let Err(d) = index.resolve(&name) else { continue };
                if !(1023..=1024).contains(&d[0].message.len()) {
                    continue;
                }
                let mut b = vec![2];
                string(&mut b, &src);
                blob(&mut b, &role_table(&plain));
                string(&mut b, &name);
                string(&mut b, "1");
                put(&mut b, 0);
                blob(&mut b, &errors(&d).unwrap());
                emit(&b);
            }
        }
    }
    let rename = [Op::RenameToken { from: "ink".into(), to: "fresh".into() }];
    for meta in ["pair=\"a, b\"", "pair=\"a,b\"", "pair=\"b\"", "pair=a,b", "abcd=ink", "abcd=ink pair=ink", "pair=\"a, ink\"", "pair=b  abcd=b,ink", "pair=\"a ,ink\"", "pair=\" a,ink\"", "pair=\"ink, a \"", "pair=\"a\\\\,ink\"", "pair=\"a\\\",ink\""] {
        let src = format!("forma p\n\ntheme\n  a = #fff\n  b = #000\n  ink = #111\n  bg = a  {meta}\n");
        both(&src, &rename, &plain);
    }
    let unset = [Op::UnsetParam { name: "Card.gap".into(), when: vec![], respell: None }];
    let set = |name: &str| [Op::SetParam { name: name.into(), when: vec![], value: "3px".into(), respell: None }];
    for src in [
        "forma p\nparams\n  Card.gap = 1px\n\ntheme\n  ink = #fff\n",
        "forma p\n\ntheme\n  ink = #fff\nparams\n  Card.gap = 1px\n\naxes\n  tone = a | b\n",
        "forma p\n\ntheme\n  ink = #fff\n\n\nparams\n  Card.gap = 1px\n",
        "forma p\n\ntheme\n  ink = #fff\nparams\n  Card.gap = 1px\n",
        "forma p\n\ntheme\n  ink = #fff\n\nparams\n  Card.gap = 1px\n\n",
        "forma p\n\nparams\n  Card.gap = 1px\n  Card.pad = 2px\n\ntheme\n  ink = #fff\n",
        "forma p\n\nparams\n  Card.gap = 1px\n   Card.pad = 2px\n\ntheme\n  ink = #fff\n",
        "forma p\n\nparams\n   Card.pad = 2px\n  Card.gap = 1px\n\ntheme\n  ink = #fff\n",
        "forma p\n\nparams\n    Card.pad = 2px\n  Card.gap = 1px\n\ntheme\n  ink = #fff\n",
    ] {
        both(src, &unset, &plain);
        both(src, &set("Card.new"), &plain);
        both(src, &set("Card.gap"), &plain);
    }
    let base = "forma p\n\naxes\n  tone = light | dark\n\ntheme\n  top = #111\n  LABEL = #bbb\n  bg = top\n  last = #fff\n";
    let add = |name: &str| Op::AddToken {
        name: name.into(),
        kind: None,
        value: "#123".into(),
        meta: vec![],
        whens: vec![],
        comment: None,
        before: None,
    };
    let write = |name: &str, value: &str| Op::SetToken { name: name.into(), when: vec![], value: value.into(), at: None, comment: None };
    // A set that gives an early token its first `when` line, before or
    // after new tokens with `when` lines, where the design's `when`
    // lines are not at the default indent: order decides the indent.
    let themed = |name: &str| Op::AddToken {
        name: name.into(),
        kind: None,
        value: "#123".into(),
        meta: vec![],
        whens: vec![(vec![("tone".into(), "dark".into())], "#456".into(), None)],
        comment: None,
        before: None,
    };
    let dark = |name: &str| Op::SetToken { name: name.into(), when: vec![("tone".into(), "dark".into())], value: "#000".into(), at: None, comment: None };
    for indent in ["   ", "      ", "        "] {
        let src = format!("forma p\n\naxes\n  tone = light | dark\n\ntheme\n  top = #111\n  ink = #123456\n{indent}when tone=dark: #abc\n  bg = ink\n  last = #fff\n");
        for ops in [
            vec![dark("top"), write("bg", "#111"), themed("n1"), add("n2")],
            vec![write("bg", "#111"), dark("top"), add("n2"), themed("n1")],
            vec![themed("n1"), add("n2"), dark("top"), write("bg", "#111")],
            vec![dark("top"), dark("last"), themed("n1"), themed("n2")],
        ] {
            speculative(&src, &ops, &plain);
            both(&src, &ops, &plain);
        }
    }
    for ops in [
        vec![add("Label"), add("n2"), write("Label", "#000"), write("bg", "#111")],
        vec![add("n1"), add("n2"), write("n1", "#000"), write("bg", "#111")],
        vec![add("n1"), add("n2"), write("bg", "#000"), write("n1", "#111")],
        vec![write("bg", "#000"), write("Label", "#111"), add("Label"), add("n2")],
    ] {
        speculative(base, &ops, &roles);
        both(base, &ops, &roles);
    }
}

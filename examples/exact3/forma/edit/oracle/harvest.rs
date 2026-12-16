use exact_forma::params::Params;
use exact_forma::{Diagnostic, EditNames, Edited, Op, Role, Vocab};
type Answer = Result<Edited, Vec<Diagnostic>>;

fn blob(b: &mut Vec<u8>, v: &[u8]) {
    put(b, v.len() as u32);
    b.extend(v)
}
fn emit(bytes: &[u8]) {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for c in bytes {
        write!(out, "{c:02x}").unwrap();
    }
    println!("{out}");
}
fn capture(label: &str, bytes: &[u8]) {
    let mut digest = 0xcbf29ce484222325u64;
    for &b in bytes {
        digest = (digest ^ b as u64).wrapping_mul(1099511628211)
    }
    println!("! {label} {} {digest:016x}", bytes.len());
}
fn errors(d: &[Diagnostic]) -> Option<Vec<u8>> {
    let mut b = vec![];
    for e in d {
        let id = match e.id {
            "forma-header" => 100,
            "forma-indent" => 101,
            "forma-block" => 102,
            "forma-syntax" => 103,
            "forma-component" => 104,
            "forma-fmt" => 105,
            "forma-edit" => 106,
            "forma-value-size" => 107,
            "forma-value-depth" => 108,
            _ => return None,
        };
        put(&mut b, (16 + e.message.len()) as u32);
        put(&mut b, id);
        put(&mut b, e.line);
        put(&mut b, e.col);
        b.extend(e.message.as_bytes());
    }
    Some(b)
}
fn record(src: &str, ops: &[Op], v: &Vocab, mode: u8, answer: Answer) -> Answer {
    let p = packet(ops);
    let roles = role_table(v);
    let mut data = vec![1, mode];
    string(&mut data, src);
    blob(&mut data, &p);
    blob(&mut data, &roles);
    let mut inv = vec![];
    let mut err = vec![];
    let mut output = "";
    let eligible = match &answer {
        Ok(changed) => {
            output = &changed.text;
            for op in &changed.inverse {
                let Op::Restore {
                    line,
                    remove,
                    newline,
                    lines,
                } = op
                else {
                    unreachable!()
                };
                put(&mut inv, *line);
                put(&mut inv, *remove);
                put(&mut inv, *newline as u32);
                put(&mut inv, lines.len() as u32);
                for s in lines {
                    string(&mut inv, s);
                }
            }
            changed.inverse.len() == 1
        }
        Err(d) => {
            let staged = errors(d);
            let local = staged.is_some()
                && d[0].id.starts_with("forma-")
                && (matches!(
                    d[0].id,
                    "forma-edit" | "forma-value-size" | "forma-value-depth"
                ) || exact_forma::parse(src).is_err())
                && !d[0].message.contains("change what a value folds to");
            err = staged.unwrap_or_else(|| format!("{d:?}").into_bytes());
            local
        }
    };
    string(&mut data, output);
    blob(&mut data, &inv);
    blob(&mut data, &err);
    if eligible && src.len() < 1000 && data.len() < 12000 {
        emit(&data)
    } else {
        capture("edit", &data)
    }
    answer
}
fn apply(s: &str, op: &Op, v: &Vocab) -> Answer {
    record(
        s,
        std::slice::from_ref(op),
        v,
        0,
        exact_forma::apply(s, op, v),
    )
}
fn apply_all(s: &str, ops: &[Op], v: &Vocab) -> Answer {
    record(s, ops, v, 0, exact_forma::apply_all(s, ops, v))
}
fn apply_all_with(s: &str, ops: &[Op], v: &Vocab, params: &Params) -> Answer {
    record(s, ops, v, 0, exact_forma::apply_all_with(s, ops, v, params))
}
fn undo(s: &str, ops: &[Op], v: &Vocab) -> Answer {
    record(s, ops, v, 1, exact_forma::undo(s, ops, v))
}
fn plan(
    files: &[(String, String)],
    ops: &[(String, Op)],
    v: &Vocab,
    undo: bool,
    synthetic: exact_forma::Synthetic,
) -> Result<exact_forma::Planned, exact_forma::Refused> {
    let result = exact_forma::plan(files, ops, v, undo, synthetic);
    capture("plan", format!("{files:?}{ops:?}{result:?}").as_bytes());
    result
}
fn declarations() {
    let v = Vocab {
        roles: vec![Role {
            name: "label".into(),
            system: false,
            fallback: Default::default(),
            accent: false,
        }],
        ..Default::default()
    };
    for s in ["forma a\n\ndials\n  pad: length = 1px\n  zoom: number = 1 in 0..2\n  fill: color = #111111\n\ntheme\n  label = #222222\n  pad = 2px\n  ink = #444444\n",
              "forma b\n\ntheme\n  label = #111111\n  -exact-label = #222222\n  label = #333333\n","forma empty\n"]{
        let index=EditNames::parse(s,&v).unwrap();
        for name in ["pad","dial:pad","token:pad","dial:zoom","fill","-EXACT-label","token:label","label","ink","absent","dial:","token:","token:-exact-label","dial:PAD","dial:Zoom","token:PAD","token:LABEL","token:Ink","PAD","ZOOM"]{
            for value in ["inherit","4px"]{
                let mut b=vec![2];string(&mut b,s);blob(&mut b,&role_table(&v));string(&mut b,name);string(&mut b,value);
                match index.resolve(name){
                    Err(d)=>{put(&mut b,0);blob(&mut b,&errors(&d).unwrap());}
                    Ok(r)=>{
                        put(&mut b,r.name.line);put(&mut b,r.name.col);string(&mut b,&r.name.value);put(&mut b,r.is_dial() as u32);
                        match r.set(value){
                            Ok(Op::SetToken{..})=>put(&mut b,1),
                            Ok(Op::SetDial{..})=>put(&mut b,0),
                            Err(d)=>{put(&mut b,2);blob(&mut b,&errors(&d).unwrap());}
                            _=>unreachable!()
                        }
                    }
                }
                emit(&b)
            }
        }
    }
}
fn boundaries() {
    let v = Vocab::default();
    let s = "forma t\n\naxes\n  tone = a | b\n\ntheme\n  ink = #111111\n  other = ink\n";
    let set = |name: &str, value: &str| Op::SetToken {
        name: name.into(),
        value: value.into(),
        when: vec![],
        comment: None,
        at: None,
    };
    let add = |name: &str| Op::AddToken {
        name: name.into(),
        kind: None,
        value: "#111111".into(),
        before: None,
        comment: None,
        meta: vec![],
        whens: vec![],
    };
    for value in [
        "",
        "  ",
        "v\rx",
        "v\nx",
        "ink // y",
        "thing=val",
        "in",
        "x in y",
        "3px",
        "  #123456  ",
        "f(f(x))",
        "inherit",
        &"a".repeat(4097),
        &"(".repeat(33),
    ] {
        let _ = apply(s, &set("ink", value), &v);
    }
    for name in [
        "",
        "-",
        "a..b",
        "ink.missing",
        "not here",
        "-exact-ink",
        &"n".repeat(4097),
    ] {
        let _ = apply(s, &set(name, "#fff"), &v);
    }
    for op in [
        Op::SetDial {
            name: "gone".into(),
            value: "3".into(),
        },
        Op::RemoveAxisValue {
            axis: "tone".into(),
            value: "z".into(),
        },
        Op::AddAxisValue {
            axis: "tone".into(),
            value: "a".into(),
            before: None,
        },
        Op::AddAxisValue {
            axis: "tone".into(),
            value: "c".into(),
            before: Some("z".into()),
        },
        Op::AddAxisValue {
            axis: "tone".into(),
            value: "c".into(),
            before: Some("a".into()),
        },
        Op::AddAxisValue {
            axis: "absent".into(),
            value: "v".into(),
            before: None,
        },
        Op::AddAxis {
            name: "new".into(),
            values: vec![],
            under_dark: false,
        },
        Op::AddAxis {
            name: "new".into(),
            values: vec!["a".into(), "a".into()],
            under_dark: false,
        },
        Op::AddAxis {
            name: "new".into(),
            values: vec!["bad value".into()],
            under_dark: false,
        },
        Op::AddAxis {
            name: "new".into(),
            values: vec!["one".into(), "two".into()],
            under_dark: true,
        },
        Op::RenameToken {
            from: "ink".into(),
            to: "other".into(),
        },
        Op::RenameToken {
            from: "ink".into(),
            to: "SRGB".into(),
        },
        Op::RenameToken {
            from: "ink".into(),
            to: "-exact-z".into(),
        },
        Op::UnsetTokenWhen {
            name: "ink".into(),
            when: vec![("tone".into(), "a".into())],
        },
        Op::RemoveToken {
            name: "lost".into(),
        },
        add("ink"),
        Op::Restore {
            line: 0,
            remove: 0,
            lines: vec![],
            newline: false,
        },
    ] {
        let _ = apply(s, &op, &v);
    }
    for meta in [
        "pair=ink",
        "bad",
        "=a",
        "foo=",
        "k=x b=y",
        "k=x\ry",
        "k=\"\\q\"",
        "k=//oops",
    ] {
        let mut op = add("new");
        if let Op::AddToken {
            meta: ref mut m, ..
        } = op
        {
            m.push(meta.into());
        }
        let _ = apply(s, &op, &v);
    }
    for (line, remove, text) in [
        (0, 0, "a"),
        (10, 0, "b"),
        (1, u32::MAX, "c"),
        (1, 1, "x\ry"),
        (1, 1, "x\ny"),
        (1, 1, "x\r"),
        (1, 0, ""),
        (8, 0, "x"),
    ] {
        let _ = undo(
            s,
            &[Op::Restore {
                line,
                remove,
                lines: vec![text.into()],
                newline: true,
            }],
            &v,
        );
    }
    for (line, remove, lines, newline) in [
        (1, s.lines().count() as u32, vec![], false),
        (1, s.lines().count() as u32, vec![], true),
        (s.lines().count() as u32 + 1, 0, vec![String::new()], false),
    ] {
        let _ = undo(
            s,
            &[Op::Restore {
                line,
                remove,
                lines,
                newline,
            }],
            &v,
        );
    }
    let _ = undo(s, &[add("new")], &v);
    for end in ["", "\n"] {
        let input = format!("forma p1898\n\ntheme\n  ink = #fff\n\n  bg = #aaa{end}");
        let _ = apply(&input, &Op::RemoveToken { name: "bg".into() }, &v);
    }
    let _ = apply_all(s, &[], &v);
    let _ = apply("bad header", &add("new"), &v);
    let param="forma t\n\naxes\n  tone = a | b\n\nparams\n  Card.gap = 2px // test\n    when tone=b: 3px\n\ntheme\n  a = 1px\n";
    for when in [
        vec![],
        vec![("tone".into(), "b".into())],
        vec![("tone".into(), "a".into())],
    ] {
        for name in ["Card.gap", "a.contract#Card.gap"] {
            let respell = (name != "Card.gap").then(|| "Card.gap".to_string());
            let _ = apply(
                param,
                &Op::SetParam {
                    name: name.into(),
                    when: when.clone(),
                    respell: respell.clone(),
                    value: "8px".into(),
                },
                &v,
            );
            let _ = apply(
                param,
                &Op::UnsetParam {
                    name: name.into(),
                    when: when.clone(),
                    respell,
                },
                &v,
            );
        }
    }
    let mut seed = 1773u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut ops = vec![
            set("ink", &format!("#{:06x}", seed & 0xffffff)),
            set("other", "#111111"),
        ];
        if seed & 2 != 0 {
            ops.insert(1, add("t1"));
            ops.push(add("t2"))
        }
        if seed & 4 != 0 {
            ops.push(set("ink", "#222222"))
        }
        if seed & 8 != 0 {
            ops.push(Op::SetToken {
                name: "ink".into(),
                when: vec![("tone".into(), "b".into())],
                value: "#333333".into(),
                at: Some(0),
                comment: Some("// note".into()),
            })
        }
        let _ = apply_all(s, &ops, &v);
    }
}

fn extra() {
    let v = Vocab::default();
    let theme="forma t\n\naxes\n  tone = a | b\n\ntheme\n  old = #000000\n      when tone=b: #111111\n  last = #222222\n";
    let op = Op::AddToken {
        name: "new".into(),
        kind: Some("color".into()),
        value: "#333333".into(),
        before: None,
        comment: Some("// new".into()),
        meta: vec!["label=\"A b\"".into()],
        whens: vec![(
            vec![("tone".into(), "b".into())],
            "#444444".into(),
            Some("// deep".into()),
        )],
    };
    let _ = apply(theme, &op, &v);
    let _ = apply("forma a\r\n", &op, &v);
    let mut plain = op.clone();
    if let Op::AddToken {
        kind,
        whens,
        before,
        ..
    } = &mut plain
    {
        *kind = None;
        whens.clear();
        *before = Some("last".into())
    }
    let _ = apply(theme, &plain, &v);
    if let Op::AddToken { before, .. } = &mut plain {
        *before = Some("gone".into())
    }
    let _ = apply(theme, &plain, &v);
    if let Op::AddToken { before, .. } = &mut plain {
        *before = None
    }
    for s in ["forma t\n", "forma t\n\ntheme\n", "forma t\r\n\r\n", theme] {
        let _ = apply(s, &plain, &v);
    }
    let list = vec![
        ("label".to_string(), false),
        ("LABEL".to_string(), true),
        ("".to_string(), false),
    ];
    let roles = role_bytes(list.iter().map(|(s, b)| (s.as_str(), *b)));
    for name in ["label", "-exact-label", "", "-exact-"] {
        let mut row = vec![0];
        blob(&mut row, &roles);
        string(&mut row, name);
        let selected = reference::role_key(&list, name);
        put(
            &mut row,
            list.iter()
                .position(|(s, _)| Some(s) == selected.as_ref())
                .map_or(u32::MAX, |n| n as u32),
        );
        emit(&row);
    }
    let index = EditNames::parse("forma t\n\ntheme\n  one = #000\n  two = #fff\n", &v).unwrap();
    for q in ["one", "two"] {
        let mut b = vec![3];
        let mut names = vec![];
        string(&mut names, "one");
        string(&mut names, "two");
        blob(&mut b, &names);
        string(&mut b, q);
        put(&mut b, index.resolve(q).unwrap().name.line - 4);
        emit(&b);
    }
    for value in ["", "plain", "-#%._", "héllo", "a b", "a,b", "a\\b", "a\"b"] {
        let mut b = vec![4];
        string(&mut b, value);
        string(&mut b, &reference::meta_word("key", value));
        emit(&b);
    }
}

fn condition_cases() {
    let v = Vocab::default();
    let s="forma t\n\naxes\n  tone = a | b\n  size = s | m\n\ntheme\n  ink = #111111\n      when tone=b: #222222\n  last = #333333\n";
    let write = |conds: &[(&str, &str)], v: &str| Op::SetToken {
        name: "ink".into(),
        when: conds
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect(),
        value: v.into(),
        comment: Some("// note".into()),
        at: Some(0),
    };
    let one = write(&[("size", "m")], "#555555");
    let both = write(&[("tone", "a"), ("size", "m")], "#444444");
    let swap = write(&[("size", "m"), ("tone", "a")], "#666666");
    let _ = apply(s, &both, &v);
    let _ = apply_all(s, &[both.clone(), swap.clone()], &v);
    let _ = apply_all(s, &[one, both, swap], &v);
    let _ = apply(
        s,
        &Op::RemoveToken {
            name: "last".into(),
        },
        &v,
    );
    let _ = apply(
        "forma t\n\ntheme\n  a = #fff\n",
        &Op::RemoveToken { name: "a".into() },
        &v,
    );
    for value in ["#abc", "x=y z", "3", "100", "2px"] {
        let src = "forma t\n\ndials\n  gap: length = 2px  in 1px..9px\n\ntheme\n  z = gap\n";
        let _ = apply(
            src,
            &Op::SetDial {
                name: "gap".into(),
                value: value.into(),
            },
            &v,
        );
    }
    let _ = apply_all(
        "forma t\n\ndials\n  d: number = 1\n\ntheme\n  a = #000000\n",
        &[
            Op::SetDial {
                name: "d".into(),
                value: "x=y z".into(),
            },
            Op::SetDial {
                name: "d".into(),
                value: "2".into(),
            },
        ],
        &v,
    );
    let _ = apply(
        "forma t\n\ntheme\n  base = #fff\n  ink = #000  pair=base\n\nexports\n  base\n",
        &Op::RenameToken {
            from: "base".into(),
            to: "new.base".into(),
        },
        &v,
    );
    let _ = apply(
        "forma t\n\ntheme\n  one = #000000\n  two = #fff\n  ink = #000  pair=\"one, two\"\n",
        &Op::RenameToken {
            from: "two".into(),
            to: "fresh".into(),
        },
        &v,
    );
    let _ = apply(
        "forma t\n\naxes\n  tone = a | b\n\ntheme\n  ink = #fff\n",
        &Op::RemoveAxisValue {
            axis: "tone".into(),
            value: "b".into(),
        },
        &v,
    );
    let _ = apply_all(
        s,
        &[
            Op::RemoveToken {
                name: "last".into(),
            },
            write(&[], "#ffffff"),
        ],
        &v,
    );
}

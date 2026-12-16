use crate::{control_roles as roles, cx::LowerCx, dr_view::View, icons::Target};
use contract_syntax::{Expr, Node, Span};
use serde_json::{Value, json};

pub fn controls(cases: &mut Vec<Value>) {
    let all = "android terminal windows linux macos ios web tvos";
    let inputs = [
        ("macos", "input type=\"range\" accent-color=\"blue\""),
        (
            "macos",
            "input type=\"checkbox\" disabled=true\n    input type=\"radio\" disabled=true",
        ),
        (all, "select"),
        (
            all,
            "column\n      progress value=3\n      progress start=5\n      progress\n      select",
        ),
        ("linux android", "select"),
        ("linux", "select"),
        ("web", "select"),
        (all, "button buttonStyle=\"filled\" disabled=true"),
        (all, "button buttonStyle=\"prominent-glass\" disabled=false"),
        ("ios", "button buttonStyle=\"bordered-prominent\""),
        (
            "macos",
            "input switch type=\"checkbox\"\n    input type=\"checkbox\" role=\"SWITCH\" disabled=true",
        ),
        (
            "macos",
            "input\n    input type=\"text\" background=\"red\"\n    textarea",
        ),
        (
            "macos",
            "input type=\"email\" background-color=\"red\"\n    input type=\"search\" background=none",
        ),
        (
            "macos",
            "column accent-color=\"red\"\n      select accent-color=\"auto\"\n      select accent-color=none",
        ),
        (all, "select appearance=\"NONE\""),
        (all, "input type=(ok ? \"radio\" : \"range\") disabled=ok"),
        ("web macos", "select class=(ok ? Hot : Cold)"),
        ("macos", "input class=(ok ? Hot : Cold) type=\"checkbox\""),
        (
            all,
            "column class=Hot\n      button buttonStyle=\"prominent-clear-glass\"\n      select",
        ),
        (
            all,
            "select class=\"Hot Cold\" accent-color=(ok ? none : \"auto\")",
        ),
        (
            "macos",
            "input type=ok\n    input type=\"file\"\n    progress value=false start=true",
        ),
        ("terminal", "select"),
        ("web", "select appearance=\"auto\""),
        ("web", "button buttonStyle=\"filled\""),
    ];
    for (i, (hosts, body)) in inputs.iter().enumerate() {
        let src = format!(
            "style Hot\n  accent-color=\"blue\"\n  role=\"switch\"\nstyle Cold\n  appearance=\"none\"\ncomponent App\n  state ok = false\n  view\n    {body}\n"
        );
        let file = contract_syntax::parse(&src).unwrap_or_else(|e| panic!("{src} {e:?}"));
        let mut cx = LowerCx::default();
        for host in hosts.split_whitespace() {
            cx.targets.push(Target {
                name: host.to_owned(),
                from: vec![format!("`{host}/`")],
            });
        }
        let ink = if i == 23 {
            None
        } else {
            Some((if i == 8 { 1.059 } else { 2.999 }, i % 2 == 1))
        };
        roles::note_accent(&mut cx, ink);
        let (r, d) = cx.accent_ink.unwrap_or((3.0, false));
        cases.push(
            json!(["control_roles_note_accent",[ink.is_some(),r.to_bits(),d],
            {"ret":true,"ink":if ink.is_some(){[1,r.to_bits(),d as u64]}else{[0;3]}}]),
        );
        if i != 0 && i != 13 {
            cx.roles.push(("AccentColor".into(), Span::at(1, 1, 1, 0)));
        }
        cx.roles.push(("Field".into(), Span::at(2, 2, 2, 0)));
        record(cases, &file, &cx);
    }
}

fn record(cases: &mut Vec<Value>, file: &contract_syntax::File, cx: &LowerCx) {
    let nodes = &file.components[0].view;
    let (r, d) = cx.accent_ink.unwrap_or((3.0, false));
    let mut errors = vec![];
    roles::unreachable(cx, nodes, &file.styles, &mut errors);
    let mut v = View::new(&file.styles);
    v.pack(cx, nodes);
    let mut text = String::new();
    let mut rows = vec![];
    for e in errors {
        text += &e.message;
        rows.extend([
            match e.id {
                "forma-contrast" => 1,
                "forma-unreachable" => 2,
                _ => panic!(),
            },
            v.spans.iter().position(|s| *s == e.span).unwrap(),
            text.len(),
        ]);
    }
    cases.push(
        json!(["control_roles",[v.text,v.attrs,v.expr,v.classes,v.nodes,v.targets,v.roles,r,d],
            {"ret":rows.len()/3,"records":rows,"dst":text}]),
    );
    if let contract_syntax::Node::Element { attrs, .. } = &nodes[0] {
        let mut view = View::new(&file.styles);
        let [lo, hi] = view.attributes(attrs);
        let ids: Vec<_> = roles::Rows::of(attrs, &file.styles)
            .all()
            .map(|a| view.refs.iter().position(|v| std::ptr::eq(a, *v)).unwrap())
            .collect();
        cases.push(json!([
            "control_roles_all",
            [view.text, view.attrs, view.expr, view.classes, lo, hi],
            ids
        ]));
    }
}

// Exercise each decision in isolation. The parser rejects duplicate
// attributes, so the second opaque class is a direct AST input.
pub fn audit(cases: &mut Vec<Value>) {
    let mut cx = LowerCx::default();
    cx.targets.push(Target {
        name: "macos".into(),
        from: vec!["`macos/`".into()],
    });
    let span = Span::at(1, 1, 1, 0);
    cx.roles.push(("AccentColor".into(), span));
    cx.roles.push(("Field".into(), Span::at(2, 1, 1, 0)));
    for (i, body) in [
        r#"input class=Hot type="text" role="none""#,
        "input class=Hot",
        r#"input class=true type="text""#,
        r#"input class=Hot type="checkbox""#,
        r#"input type="""#,
        r#"input type="file""#,
        r#"select class="hot""#,
        r#"select class="Hot""#,
        r#"input class=Hot type="checkbox""#,
        r#"input type="checkbox""#,
        r#"input type="checkbox""#,
        r#"input type="checkbox""#,
        r#"input type="checkbox""#,
        "select",
    ]
    .iter()
    .enumerate()
    {
        let src = format!(
            "style Hot\n  type=\"range\"\n  accent-color=\"red\"\ncomponent App\n  view\n    {body}\n"
        );
        let mut file = contract_syntax::parse(&src).unwrap();
        let Node::Element {
            attrs, positional, ..
        } = &mut file.components[0].view[0]
        else {
            unreachable!()
        };
        match i {
            8 => {
                let mut opaque = attrs[0].clone();
                opaque.value = Expr::Bool(true, span);
                attrs.insert(1, opaque);
            }
            9 | 13 => positional.push(Expr::Ident("switch".into(), span)),
            10 => positional.push(Expr::Ident("Switch".into(), span)),
            11 => positional.push(Expr::Str("switch".into(), span)),
            12 => positional.extend([Expr::Bool(false, span), Expr::Ident("switch".into(), span)]),
            _ => {}
        }
        record(cases, &file, &cx);
    }
}

pub fn floats(cases: &mut Vec<Value>) {
    let file = contract_syntax::parse("component App\n  view\n    button buttonStyle=\"filled\"\n")
        .unwrap();
    let nodes = &file.components[0].view;
    let edge = 3.0f64.to_bits();
    for (i, bits) in [
        0,
        1,
        1 << 63,
        (1 << 63) + 1,
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        f64::NAN.to_bits(),
        0xfff8000000000037,
        0x7ff0000000000001,
        edge - 1,
        edge,
        edge + 1,
        (-1.239f64).to_bits(),
        2.99f64.to_bits(),
        f64::MIN.to_bits(),
        (-1e100f64).to_bits(),
        f64::MIN_POSITIVE.to_bits(),
        0.001f64.to_bits(),
    ]
    .into_iter()
    .enumerate()
    {
        let mut cx = LowerCx::default();
        let dark = i % 2 == 1;
        cx.roles.push(("AccentColor".into(), Span::at(1, 1, 1, 0)));
        roles::note_accent(&mut cx, Some((f64::from_bits(bits), dark)));
        let (stored, d) = cx.accent_ink.unwrap();
        cases.push(json!(["control_roles_note_accent",[true,bits,dark],
            {"ret":true,"ink":[1,stored.to_bits(),d as u64]}]));
        let mut errors = vec![];
        roles::unreachable(&cx, nodes, &file.styles, &mut errors);
        let mut v = View::new(&file.styles);
        v.pack(&cx, nodes);
        let mut text = String::new();
        let mut rows = vec![];
        for e in errors {
            text += &e.message;
            rows.extend([
                match e.id {
                    "forma-contrast" => 1,
                    "forma-unreachable" => 2,
                    _ => panic!(),
                },
                v.spans.iter().position(|s| *s == e.span).unwrap(),
                text.len(),
            ]);
        }
        cases.push(
            json!(["control_roles",[v.text,v.attrs,v.expr,v.classes,v.nodes,v.targets,v.roles,{"bits":bits},d],
            {"ret":rows.len()/3,"records":rows,"dst":text}]),
        );
    }
}

// Keep both sides of each decision on the Rust path, including the
// declaration span and ordered class rows, even when the count agrees.
pub fn boundaries(cases: &mut Vec<Value>) {
    let mut cx = LowerCx::default();
    cx.targets.push(Target {
        name: "macos".into(),
        from: vec!["\x60macos/\x60".into()],
    });
    let first = (String::from("AccentColor"), Span::at(11, 3, 5, 0));
    let second = ("AccentColor".into(), Span::at(19, 7, 9, 0));
    cx.roles.push(("Field".into(), first.1));
    cx.roles.push(first);
    for (i, body) in [
        r#"select appearance=(ok ? "none" : none)"#,
        r#"select appearance=(ok ? "none" : "NONE")"#,
        "progress value=3 start=5",
        "progress start=5",
        "progress value=3",
        "progress value=false start=5",
        "select class=\"Cold\u{85}Hot\"",
        "select class=\"Cold Hot\"",
        "select class=\"Cold\u{200b}Hot\"",
        "select class=\"Cold\u{a0}Hot\"",
        r#"select Accent-Color="blue""#,
        r#"select accent-color="blue""#,
        "select",
        "select",
        r#"select title="Hot""#,
        r#"select class="Hot""#,
        r#"select accent-color=(ok ? "auto" : none)"#,
        r#"select accent-color=(ok ? "auto" : "red")"#,
        r#"select accent-color=(ok ? "auto" : "auto")"#,
    ]
    .iter()
    .enumerate()
    {
        let src = format!(
            "style Cold\n  role=\"switch\"\nstyle Hot\n  accent-color=\"red\"\ncomponent App\n  state ok = false\n  view\n    {body}\n"
        );
        let file = contract_syntax::parse(&src).unwrap_or_else(|e| panic!("{src} {e:?}"));
        if i == 12 {
            cx.roles.push(second.clone());
        } else if i == 13 {
            cx.roles.swap(1, 2);
        }
        record(cases, &file, &cx);
    }
}

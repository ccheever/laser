use super::*;
use crate::diagnostics_rows::call;
#[test]
fn priority() {
    let f = contract_syntax::parse(include!("clock_case.rs")).unwrap();
    for id in [
        "lower-count-plural",
        "lower-symbol-alias",
        "lower-header-unplaced",
    ] {
        for count in [0, 19, 20, 21] {
            let prior = vec![
                LowerError {
                    id,
                    message: String::new(),
                    span: Span::default()
                };
                count
            ];
            compare(&f, prior);
        }
    }
}
fn compare(f: &contract_syntax::File, prior: Vec<LowerError>) {
    let mut want = prior.clone();
    let mut got = prior;
    let c = &f.components[0];
    performance_now(c, f, &mut want);
    warn_rows::clock(c, f, &mut got);
    assert_eq!(got, want, "{c:?}");
}
#[test]
fn action_calls() {
    let base = include!("clock_case.rs");
    for value in [
        "performanceNow()",
        "performanceNow() - performanceNow()",
        "performanceNow() - x",
        "x - performanceNow()",
        "time.epochAtZero + performanceNow()",
        "performanceNow() + (performanceNow() - x)",
        "performanceNow()*3",
        "performanceNow() > 0",
        "[performanceNow()]",
        "some(performanceNow())",
        "[performanceNow()].length",
        "true ? 1 : performanceNow()",
        "-performanceNow()",
        "performanceNow().x",
        "fnc(performanceNow())",
        "fnc(0)",
        "0",
        "t",
        "t + 1",
        "start",
        "start - 2",
        "wrap(start)",
    ] {
        let app=base.replace("keep(performanceNow())",&format!("keep({value})"))
            .replace("component App","fn fnc(x: number) -> number = x\nfn wrap(x: number) -> number = fnc(x)\ncomponent App")
            .replace("  mutation","  state start = 0\n  derive t = start\n  mutation")
            .replace("    send","    start = performanceNow()\n    send");
        let f = contract_syntax::parse(&app).unwrap_or_else(|e| panic!("{app} {e:?}"));
        compare(&f, vec![]);
    }
    for value in [
        "performanceNow()",
        "0",
        "time.epochAtZero",
        "performanceNow() - a",
    ] {
        let s = base
            .replace("action save", "action save(v: number)")
            .replace("keep(performanceNow())", "keep(v)")
            .replace(
                "press=save",
                &format!("press=save({value})\n    button \"again\" press=save({value})"),
            );
        compare(&contract_syntax::parse(&s).unwrap(), vec![]);
    }
}
fn parse(src: &str) -> contract_syntax::File {
    contract_syntax::parse(src).unwrap_or_else(|e| panic!("{src} {e:?}"))
}
#[test]
fn persisted() {
    for initial in [
        "0",
        "1",
        "performanceNow()",
        "none",
        "some(performanceNow())",
        "time.epochAtZero",
    ] {
        for expr in [
            "now",
            "now - start",
            "start + now",
            "now + time.epochAtZero",
            "time.epochAtZero - now",
            "time.epochAtZero + now - now",
            "now / 2",
            "now - now",
            "true ? now : start",
        ] {
            let s = format!(
                "component App\n  state start = {initial} persist\n  derive now = performanceNow()\n  action go\n    start = {expr}\n  view\n    button \"go\" press=go\n"
            );
            compare(&parse(&s), vec![])
        }
    }
}
fn colour_case(src: &str, tokens: &Tokens) {
    let f = parse(src);
    let c = &f.components[0];
    let mut want = vec![];
    let mut got = vec![];
    one_scheme(c, &f.styles, &f.fns, f.theme.as_ref(), tokens, &mut want);
    warn_rows::scheme(
        c,
        &f.styles,
        &f.fns,
        f.theme.as_ref(),
        &tokens.one,
        tokens.design,
        &mut got,
    );
    assert_eq!(got, want, "{src}");
}
#[test]
fn literal_sites() {
    let t = Tokens {
        one: vec![],
        design: true,
    };
    for name in [
        "color",
        "background-color",
        "caret-color",
        "accent-color",
        "tint-color",
        "border-color",
        "border",
        "border-top",
        "column-rule-color",
        "-webkit-text-stroke-color",
        "stroke",
        "unknown",
    ] {
        colour_case(
            &format!("component App\n  view\n    text \"literal\" {name}=\"red\"\n"),
            &t,
        );
    }
    for value in [
        "red",
        "transparent",
        "red green blue red lime, blue",
        "RED,red\u{2003}red",
        "inherit",
        "#abcdef",
        "#7770",
        "rgba(0,0,0,0)",
        "rgb(2 3 4 / 10%)",
        "rgb(255, 255, 255)",
        "color(display-p3 1 0 0)",
        "oklch(90% .2 45)",
        "light-dark(white,#fff)",
        "light-dark(RED, blue)",
        "light-dark(rgba(1,2,3,.4),rgb(1 2 3 / 40%))",
        "light-dark(#fff,#fff,#fff)",
        "foo(RED, green)",
        "var(--x, red)",
        "hsl(0 100% 50%)",
        "hwb(30 0% 40%)",
        "ReBeccAPurple",
        "1px solid #fff",
        "CanvasText",
        "",
        ") #fed ( #ffe",
    ] {
        colour_case(
            &format!("component App\n  view\n    text \"colour\" color=\"{value}\"\n"),
            &t,
        );
    }
    for expr in [
        "\"red\"",
        "true ? \"red\" : \"blue\"",
        "ink",
        "paint(ink)",
        "some(ink)",
        "\u{60}red ${ink} blue\u{60}",
    ] {
        colour_case(
            &format!(
                "fn paint(v: string) -> string = false ? v : \"pink\"\ncomponent App\n  derive ink = \"teal\"\n  view\n    column background-color=\"AccentColor\"\n      text \"x\" color={expr} border=\"1px solid red\"\n      text \"white\" color=\"#fff\"\n      svg\n        text \"skip\" color=\"blue\"\n"
            ),
            &t,
        );
    }
    colour_case(
        "style Ink\n  background-color = \"AccentColor\"\n  color = \"white\"\ncomponent App\n  view\n    column class=Ink\n      text \"x\" color=\"light-dark(white, #fff)\"\n",
        &t,
    );
}
#[test]
fn theme_entries() {
    for design in [false, true] {
        for all in [false, true] {
            let t = Tokens {
                one: vec![
                    ("label".into(), "red".into(), all),
                    ("ink".into(), "cyan".into(), all),
                ],
                design,
            };
            for text in [
                "ink",
                "ink #eee",
                "-exact-ink",
                "-EXACT-LABEL",
                "blue",
                "ink, ink",
            ] {
                colour_case(
                    &format!(
                        "theme\n  label = \"red\"\n  ink = \"cyan\"\ncomponent App\n  view\n    text \"x\" color=\"{text}\"\n"
                    ),
                    &t,
                );
            }
        }
    }
}
#[test]
fn passes() {
    for body in [
        "text \"x\" color=\"red\"",
        "column role=\"tablist\"\n      button \"tab\"",
        "image \"file.png\"",
        "view navigationKey=\"root\" navigationBack=\"back\"\n      column navigationKey=\"route\"\n        button \"back\" id=\"back\"",
        "column line-height=80\n      text \"title\" color=\"blue\"",
    ] {
        let f = parse(&format!("component App\n  view\n    {body}\n"));
        let c = contract_types::check(&f, crate::tags::style).unwrap();
        let cx = crate::cx::LowerCx::default();
        let styles = TextStyles::new();
        let v = &c.expanded.root.view;
        let Node::Element { attrs, .. } = &v[0] else {
            panic!()
        };
        for name in ["role", "color", "id", "unknown"] {
            assert_eq!(schedule::literal(attrs, name), literal(attrs, name));
            let (i, s) = schedule::lookup(attrs, name);
            assert_eq!(i != 0, has(attrs, name));
            assert_eq!(i != 0 && !s, computed(attrs, name));
        }
        assert_eq!(schedule::skip(v), v.len() - after_metadata(v).len());
        assert_eq!(schedule::refusal(v), refusals_view(v));
        assert_eq!(schedule::run(20, &cx, &c, &styles, vec![]), warnings(&c));
        let prior = (0..36)
            .map(|i| LowerError {
                id: if i < 25 {
                    "lower-symbol-alias"
                } else {
                    "lower-count-plural"
                },
                message: format!("item {}", i % 7),
                span: Span::default(),
            })
            .collect::<Vec<_>>();
        assert_eq!(
            schedule::run(21, &cx, &c, &styles, prior.clone()),
            with_text_styles(&cx, &c, &styles, prior)
        );
    }
}
#[test]
fn bindings() {
    let base = include!("clock_case.rs");
    let source=base.replace("    send wrote = keep(performanceNow())","    match some(performanceNow()):\n      some(x):\n        send wrote = keep(x)\n      none:\n        send wrote = keep(0)");
    compare(&parse(&source), vec![]);
    let source = base
        .replace("action save", "action save(v: number)")
        .replace("keep(performanceNow())", "keep(v)")
        .replace(
            "button \"Save\" press=save",
            "for value, i in [3, 5] key=i:\n      button \"Save\" press=save(performanceNow() - i)",
        );
    compare(&parse(&source), vec![]);
    let t = Tokens {
        one: vec![],
        design: false,
    };
    for v in [
        "light-dark(white,hsl(0 0% 100%))",
        "light-dark(rgb(255,255,255),#fff)",
        "#fff",
        "WHITE",
        "white, #eee",
    ] {
        colour_case(
            &format!(
                "component App\n  view\n    column background-color=\"AccentColor\"\n      text \"x\" color=\"{v}\"\n"
            ),
            &t,
        );
    }
}
#[test]
fn literals() {
    for s in [
        "",
        "red",
        "RED",
        " #fff ",
        "transparent",
        "rgba(0,0,0,0)",
        "rgb(1 2 3)",
        "light-dark(white,#fff)",
        "light-dark(red,blue)",
        " light-dark(red,red) ",
        "\u{2003}LiGhT-DaRk( white , #fff )\t",
        " light-dark(red,blue) ",
        " light-dark(red,red,red) ",
        " light-dark(transparent,transparent) ",
        " rgb(1 2 3) ",
        "light-dark(red,red)trailing",
        "color(display-p3 1 1 1)",
        "-exact-label",
        "rgb(1 2 3 / 0.0000001)",
        "rgb(1 2 3 / 0.0019607841)",
        "rgb(1 2 3 / 0.0019607843)",
        "rgb(1 2 3 / 0.0019607845)",
        "light-dark(rgb(1 2 3 / .0019607841),#01020301)",
        "light-dark(rgb(1 2 3 / .0019607845),#01020301)",
        "var(red)",
        "light-dark(rgb(0,0,0),black)",
    ] {
        crate::lint::capture::record(26, s.as_bytes(), &[literal_colour(s) as u8]);
        assert_eq!(call(26, s.as_bytes()), [literal_colour(s) as u8], "{s}");
    }
}
#[test]
fn headers() {
    for body in [
        "text \"inside\"\n      button \"sibling\" id=\"back\"",
        "header\n          button \"back\" id=\"back\"",
        "text \"x\"\n        header\n          button \"back\" id=\"back\"",
        "button \"back\" id=\"back\" display=\"none\"",
        "button \"back\" id=\"back\" popover=\"auto\"",
        "dialog\n          button \"back\" id=\"back\"",
        "if true:\n          header\n            button \"back\" id=\"back\"\n        button \"back\" id=\"back\"",
    ] {
        let f = parse(&format!(
            "component App\n  view\n    view navigationKey=\"root\" navigationBack=\"back\"\n      column navigationKey=\"route\"\n        {body}\n"
        ));
        let c = contract_types::check(&f, crate::tags::style).unwrap();
        assert_eq!(
            schedule::run(
                20,
                &crate::cx::LowerCx::default(),
                &c,
                &TextStyles::new(),
                vec![]
            ),
            warnings(&c),
            "{body}"
        );
    }
}

#[test]
fn view_shadowing() {
    let t = Tokens {
        one: vec![],
        design: true,
    };
    for body in [
        "match status:\n      Ready(ink):\n        text \"bound\" color=ink\n      Paused:\n        text \"other\" color=ink",
        "match option:\n      some(ink):\n        text \"bound\" color=ink\n      none:\n        text \"other\" color=ink",
        "for ink in [1] key=ink:\n      text \"bound\" color=ink",
        "for x, ink in [1] key=x:\n      text \"bound\" color=ink",
    ] {
        colour_case(
            &format!("component App:\n  derive ink = \"red\"\n  view:\n    {body}\n"),
            &t,
        );
    }
}

#[test]
fn web_only_last() {
    for message in [
        "`x` is blank on web too",
        "`x` is blank on web",
        "`x` ships web (some), where it is blank",
        "`x` ships web (some) and linux (other), where it is blank",
    ] {
        for n in [1, 19, 20, 21] {
            let mut rows = vec![LowerError {
                id: "lower-symbol-platform",
                message: message.to_string(),
                span: Span::default(),
            }];
            rows.extend((0..n).map(|_| LowerError {
                id: "lower-count-plural",
                message: "m".into(),
                span: Span::default(),
            }));
            let got = schedule::selected(rows.clone(), 22);
            crate::warning_rank::keep_first(&mut rows);
            assert_eq!(got, rows, "{message} {n}");
        }
    }
}

#[test]
fn back_lengths() {
    for name in ["", "b", "bb", "back", "é"] {
        let f = parse(&format!(
            "component App\n  view\n    view navigationKey=\"root\" navigationBack=\"{name}\"\n      column navigationKey=\"route\"\n        button \"back\" id=\"{name}\"\n"
        ));
        let c = contract_types::check(&f, crate::tags::style).unwrap();
        let want = warnings(&c);
        assert_eq!(
            want.iter().any(|e| e.id == "lower-back-twice"),
            !name.is_empty()
        );
        for op in [20, 21] {
            assert_eq!(
                schedule::run(op, &Default::default(), &c, &TextStyles::new(), vec![]),
                want
            );
        }
    }
}

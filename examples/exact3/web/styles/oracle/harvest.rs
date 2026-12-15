// Included as a test-only child of projection::styles in a scratch workspace.
#[test]
fn harvest_styles_vectors() {
    collect_options();
    collect_styles();
    collect_lengths();
    collect_controls();
    use std::{collections::BTreeSet, fmt::Write};
    let mut cases = BTreeSet::new();
    for case in super::styles_tests::cases() {
        cases.insert(case.authored);
        cases.insert(case.reference);
    }
    for text in ["", "<", "a\0\n", "\\\"'<&>", "雪😀</style>", "&amp;\\"] {
        cases.insert(text.into());
    }
    let mut state = 0x517cc1b7u32;
    for _ in 0..32 {
        let mut s = String::new();
        for _ in 0..16 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(b"<>&'\"\\ a"[state as usize >> 29] as char);
        }
        cases.insert(s);
    }
    let mut rows = String::new();
    for s in &cases {
        for (tag, result) in [
            html_css(s, HtmlCss::Attribute).into_owned(),
            html_css(s, HtmlCss::StyleElement).into_owned(),
            quoted_css(s),
        ]
        .into_iter()
        .enumerate()
        {
            writeln!(rows, "{}", serde_json::json!([tag, s, result])).unwrap();
        }
    }
    std::fs::write(std::env::var("STYLE_VECTORS").unwrap(), rows).unwrap();
    let mut table = String::new();
    for id in StyleId::ALL {
        let (tag, data, name) = match disposition(id) {
            Disposition::Print(p) => (0, p as u32, css_name(id)),
            Disposition::Behaviour(s) => (1, 0, s),
            Disposition::MergedInto(row) => (2, row as u32, ""),
            Disposition::NotYet(s) => (3, 0, s),
        };
        writeln!(
            table,
            "{}",
            serde_json::json!([
                id as u32,
                format!("{id:?}"),
                id.name(),
                tag,
                data,
                name,
                id.enum_names()
            ])
        )
        .unwrap();
    }
    std::fs::write(std::env::var("STYLE_TABLE").unwrap(), table).unwrap();
}
fn collect_options() {
    use exact_plan::{
        ActionsRow, ArmsId, Code, MutationMode, MutationsRow, SlotsId, SlotsRow, StrId, TypeKind,
        TypesId, TypesRow,
    };
    use std::fmt::Write;
    let mut cases = String::new();
    let mut run = |flag: u32, init: &[u8], actions: &[&[u8]]| {
        let mut p = exact_plan::Plan::default();
        p.strings.push("red");
        p.strings.push("blue");
        let name = StrId(0);
        let ty = TypesId(1);
        p.types.push(TypesRow {
            kind: if flag == 3 {
                TypeKind::Bool
            } else {
                TypeKind::String
            },
            elem: None,
            fields: Default::default(),
            name,
        });
        p.types.push(TypesRow {
            kind: if flag == 1 {
                TypeKind::Unit
            } else {
                TypeKind::Option
            },
            elem: (flag != 2).then_some(TypesId(0)),
            fields: Default::default(),
            name,
        });
        p.code = init.to_vec().into();
        if flag != 9 {
            p.slots.push(SlotsRow {
                name,
                ty,
                init: Code {
                    offset: 0,
                    len: init.len() as u32,
                },
                owner: (flag == 4).then_some(ArmsId(0)),
                late: flag == 5,
                persist: flag == 6,
            });
        }
        let mut mutations = vec![2u32];
        if flag == 7 {
            mutations.push(0)
        }
        for &idx in &mutations {
            p.mutations.push(MutationsRow {
                name,
                slot: SlotsId(idx),
                ty,
                refreshes: Default::default(),
                then: None,
                mode: MutationMode::ALL[0],
            });
        }
        let mut ends = vec![init.len() as u32];
        for a in actions {
            let body = Code {
                offset: p.code.len() as u32,
                len: a.len() as u32,
            };
            p.code.to_mut().extend_from_slice(a);
            p.actions.push(ActionsRow {
                name,
                body,
                params: Default::default(),
                writes: Default::default(),
            });
            ends.push(p.code.len() as u32);
        }
        let plan = crate::plan::Plan::new(&p);
        let restored = if flag == 8 { vec![0u32, 2] } else { vec![1, 3] };
        plan.facts.visit_restored_slots.replace(restored.clone());
        let row = [
            p.slots.len() as u32,
            p.types[1].kind as u32,
            p.types[1].elem.map_or(255, |_| p.types[0].kind as u32),
            (flag == 4) as u32,
            (flag == 5) as u32,
            (flag == 6) as u32,
        ];
        let result = crate::option_color::payload(&plan, 0);
        let id = match result {
            Ok(None) => -1,
            Err(_) => -2,
            Ok(Some("red")) => 0,
            Ok(Some("blue")) => 1,
            _ => unreachable!(),
        };
        writeln!(
            cases,
            "{}",
            serde_json::json!([row, mutations, restored, ends, p.code.as_ref(), id, result])
        )
        .unwrap();
    };
    let red = &[2, 0, 0, 0, 0, 5, 40];
    let blue = &[2, 1, 0, 0, 0, 5, 34, 0, 0, 0, 0];
    for flag in 0..10 {
        run(flag, red, &[]);
    }
    // The jump targets the second Return (pc 13), bypassing None and its Return.
    run(0, &[2, 0, 0, 0, 0, 5, 29, 13, 0, 0, 0, 3, 40, 40], &[]);
    run(0, &[2, 1, 0, 0, 0, 5, 29, 13, 0, 0, 0, 3, 40, 40], &[]);
    run(0, &[2, 0, 0, 0, 0, 5, 29, 12, 0, 0, 0, 3, 40, 40], &[]);
    run(0, red, &[blue]);
    run(0, &[3, 40], &[blue, blue]);
    run(0, red, &[&[3, 34, 0, 0, 0, 0], &[4, 34, 1, 0, 0, 0]]);
    run(0, red, &[&[29, 0, 0, 0, 0]]);
    run(0, red, &[&[255]]);
    for op in [29, 30, 31, 48, 49] {
        for target in [0, 1, 5, 6, 7, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20] {
            run(
                0,
                &[
                    op, target, 0, 0, 0, 3, 29, 17, 0, 0, 0, 2, 0, 0, 0, 0, 5, 40,
                ],
                &[],
            );
        }
    }
    for body in [
        &[][..],
        &[40],
        &[5, 40],
        &[3, 40],
        &[3, 5, 40],
        &[2, 0, 0, 0, 0, 40],
        &[255],
        &[2, 1],
        &[1, 0, 40],
        &[2, 1, 0, 0, 0, 39, 5, 39, 40],
        &[2, 1, 0, 0, 0, 29, 10, 0, 0, 0, 5, 40],
        &[2, 0, 0, 0, 0, 5, 40, 2, 1, 0, 0, 0, 5, 40],
    ] {
        run(0, body, &[]);
    }
    std::fs::write(std::env::var("STYLE_OPTIONS").unwrap(), cases).unwrap();
}
fn collect_styles() {
    // Contract also links this OnceLock. Make its availability independent of test order.
    exact_kernel_style::style::link_backdrop_filter();
    use exact_kernel_style::StyleValue;
    use std::{collections::BTreeSet, fmt::Write};
    let plan_data = exact_plan::Plan::default();
    let plan = crate::plan::Plan::new(&plan_data);
    let mut cases = BTreeSet::new();
    let mut add = |id: StyleId, s: &StyleProps| {
        let result = declaration(s, id, &plan);
        let text = match disposition(id) {
            Disposition::Print(p) => value(s, id, p, &plan).unwrap_or_default(),
            _ => String::new(),
        };
        let printed = s.mask.has(id);
        let input = if !printed || s.relative.get(id).is_some() {
            (0, 0u64, String::new())
        } else {
            match s.get(id) {
                RowValue::Number(n) => (1, n.to_bits(), String::new()),
                RowValue::Enum(word) => (2, 0, word.to_owned()),
                _ => (0, 0, String::new()),
            }
        };
        cases.insert(serde_json::json!([id as u32, printed, text, result, input]).to_string());
    };
    for id in StyleId::ALL {
        add(id, &StyleProps::default());
    }
    for case in super::styles_tests::cases() {
        let mut style = StyleProps::default();
        let authored = case.authored.trim_matches('"');
        let value = if let Ok(n) = case.authored.parse::<f64>() {
            StyleValue::Number(n)
        } else {
            StyleValue::Text(authored.into())
        };
        if style.set_dynamic(case.style, &value).is_ok() {
            add(case.style, &style);
        }
    }
    for id in [
        StyleId::Perspective,
        StyleId::ColumnCount,
        StyleId::StrokeMiterlimit,
        StyleId::Opacity,
        StyleId::LineClamp,
        StyleId::FontStretch,
    ] {
        for n in [0., 1., 0.25, 1.5, 2., 10., 100.] {
            let mut style = StyleProps::default();
            if style.set_dynamic(id, &StyleValue::Number(n)).is_ok() {
                add(id, &style);
            }
        }
    }
    let mut outputs = String::new();
    for row in cases {
        writeln!(outputs, "{row}").unwrap();
    }
    let mut layout = String::new();
    for v in 0..512u32 {
        let mut mask = StyleMask::EMPTY;
        for (i, id) in [
            StyleId::MarginTop,
            StyleId::MarginRight,
            StyleId::MarginBottom,
            StyleId::MarginLeft,
            StyleId::BoxSizing,
            StyleId::Width,
        ]
        .iter()
        .enumerate()
        {
            if v & (1 << i) != 0 {
                mask.set(*id);
            }
        }
        let mut state = LayoutDefaults::default();
        let tag = if v & 64 != 0 { "hr" } else { "h2" };
        let mark = state.mark(tag, v & 128 != 0, v & 256 != 0, mask);
        writeln!(layout, "{}", serde_json::json!([v, mark, state.css()])).unwrap();
    }
    let mut aux = String::new();
    for id in StyleId::ALL {
        let part = part(id).map(|(s, p)| (s, p as u32));
        writeln!(
            aux,
            "{}",
            serde_json::json!([
                id as u32,
                pattern_length(id),
                part,
                ROOT_HEIGHT_ROWS.contains(&id),
                unsupported(id)
            ])
        )
        .unwrap();
    }
    for sel in [0, 1, 2, 4, 8, 16, 128, 1024, 32768, 1048576, 0xffffffffu32] {
        let mut s = String::new();
        local_insets(&mut s, "body", sel);
        writeln!(aux, "{}", serde_json::json!([sel, s])).unwrap();
    }
    let dir = std::env::var("TMPDIR").unwrap();
    for (name, data) in [("styles", outputs), ("layout", layout), ("aux", aux)] {
        std::fs::write(format!("{dir}/{name}.jsonl"), data).unwrap();
    }
}

fn collect_lengths() {
    use std::fmt::Write;
    let mut rows = String::new();
    let raw = exact_plan::Plan::default();
    let plan = crate::plan::Plan::new(&raw);
    for css in FORMS.iter().chain(EOF_FORMS).map(|p| p.1).chain([
        "",
        "10px",
        "x;bad",
        "/*",
        "x/*/",
        "*/",
        "url(\"12%\")",
        "var()",
        "var(2px)",
        "var(foo)",
        "var(--unknown, var(--exact-keyboard-inset-bottom))",
        "var(--α)",
        "var( /* test */ --exact-safe-area-inset-top , 10%)",
        "var(--exact-safe-area-inset-left)",
        "var(--exact-keyboard-inset-bottom,1cqw)",
        "vAr(--exact-layout-margins-inset-right)",
        "calc(1.2e+2CQMin - -.5cqmax + 10%)",
        "10cqh",
        "0cqi",
        "1cqb",
        "10cqw123",
        "2cQw",
        "a10%",
        "([1cqw])",
        "calc(var(--missing) + var())",
        "min(1.0%,1px)",
        "var(var(--exact-safe-area-inset-bottom))",
        "}",
        "(",
        "]",
        "'open",
        "1px\\",
        "var(--exact-readable-content-corners-inset-left)",
        "var(--exact-safe-area-corners-inset-right)",
        "var(--exact-layout-margins-corners-inset-top)",
        "var(--exact-readable-content-inset-bottom)",
        "var(--exact-safe-area-inset-top,var(--exact-layout-margins-inset-bottom))",
        r"v\61 r(--exact-safe-area-inset-r\69 ght)",
        r"10c\71 w",
        r"var(--ex\000061ct-safe-area-inset-top)",
        r"var(\--x)",
        "var(--\0)",
        "/* 8cqb */ '10%' \"var(x)\"",
        "var(--exact-unknown-inset-left)",
        "\\",
        "\\\\",
        "1e+15",
        "url(\\000041a b)",
        "'x\ny'",
        "[",
        "#10%",
        "var(1% --exact-keyboard-inset-bottom)",
        // Independent audit and adjacent token boundaries.
        "#-5%",
        "#-5cqw",
        "width #-5e3CQW",
        "#-5cqw var(--exact-keyboard-inset-bottom)",
        "#-.5%",
        "#5%",
        "#-5\\",
        "#-5\\\n",
        "#\\-5%",
        "#-->",
        "#-",
        "@-5cqw",
        "@--x5%",
        "@-5%",
        "-\\\n5cqw",
        "1\0cqw",
        "\05%",
        "a\\\n",
        "<!--5%",
        "<!--5cqw",
        "<!--url(\\\n)@'\\\r\n'",
        "<!-5%",
        "<!--",
        "<!--var(--exact-keyboard-inset-bottom)",
        "var(<!--)",
        "var(<!--5%)",
        "-->",
        "var(-->)",
        "var( -->)",
        "var(--)",
        "var(--- >)",
        "var(--x,var(-->))",
        "var(-->5cqw)",
        "var(\\2d\\2d exact-keyboard-inset-bottom)",
        "VAR(--α)",
        "var(--exact-keyboard-inset-bottoX)",
        "var(--zzzzz-zzzz-zzzz-zzzzz-top)",
        "var(--exact-safe-area-insetXleft)",
        "var(--exact-safe-area-inset-top)",
        "var(\\)",
        "var(#x)",
        "\\76 ar(--x)",
        "var(-\\\n)",
        "var(--\\0)",
        "var(\\10fffe)",
        "var(\\10ffff)",
        "var(\\110000)",
        "var(\\ffffff)",
        "var(\\d7ff)",
        "var(\\d800)",
        "var(\\dfff)",
        "var(\\e000)",
        "var(\\0)",
        "(\\-\"0\0]@--exact-safe-area-inset-top\\29\r)",
        "('\\29\n)",
        "('\\29\x0c)",
        "('\\29\r\n)",
        "('\\000029\r\n)",
        "('\\0000290\n)",
        "('\\000029 \n)",
        "('\\29\t\n)",
        "('\\29\r\n5%')",
        "('\\29\rvar(--exact-keyboard-inset-bottom)')",
        "(\"x\n)",
        "url(  \"x\")5%",
        "url(*/\\)\n\\)a@-#[var(--exact-keyboard-inset-bottom)<!-;--)",
        "var( \\29\rcqmax\\\0)",
        "var(\\\0\\\r\ncqmin)",
        "calc(url(%/**/!\t\\)))",
        "url(a b\\)5%)",
        "url(a b\\\\)5%",
        "url(a b\\\\\\)5%)",
        "url(a b\\x)5%",
        "url(a b\\x\\)5%)",
        "(url(a b\\)5%))",
        "(url(a b\\\\)5%)",
        "url(a b)5%",
        "url(a b\\5%)",
        "url(a b\\a)5cqw",
        "/* a5% */",
        "/*x/5%/5cqw*/",
        "/*xx5%*5cqw*/",
        "/*xx5%*",
        "var(5px)",
        "var(5cqw)",
        "var(5--exact-keyboard-inset-bottom)",
        "var(-.5px)",
        "var(5%)",
        "var(5)",
        "url(a b)",
        "(url(a b))",
        "url(\\\n)",
        "\"abc",
        "1px\\\\",
        "/* open",
        "5%/*",
        "1e",
        "10cqmin;",
        "{[}]",
        "0.5e-3cqi",
        "U+5%",
        "904.9cqmin#x\\",
        "url(12cqw)",
        "url(50%)",
        "url(   '10%' )",
        "url( a b)",
        "url(abc",
        "url(a\\)b)",
        "url(a\\41 b )",
        "url(\\000041\r\nb)",
        "url(\\\n)",
        "url(\u{7f})",
        "url(\u{1})",
        "url(\0)",
        "calc(url( a b))",
        "min(10px, url(VAR(--exact-keyboard-inset-bottom,5%)))",
        "1cqw\\\\",
        "1cqw\\\n",
        "'a\\\r\nb'",
        "var(--exact-safe-area-inset-top())",
        "var(--x\\\ny)",
        "var(\\\n)",
        "var(-\\\n)",
    ]) {
        let r = LengthReads::of(css);
        let result = comparison_css(&plan, StyleId::Width, css.to_string());
        writeln!(
            rows,
            "{}",
            serde_json::json!([css, r.local_inset, r.percent, r.container, result])
        )
        .unwrap();
    }
    let dir = std::env::var("TMPDIR").unwrap();
    std::fs::write(format!("{dir}/lengths.jsonl"), rows).unwrap();
    let mut fonts = String::new();
    for (a, b, c, d, italic) in [
        (400, 400, 1000, 1000, false),
        (10, 950, 125, 1799, true),
        (100, 400, 995, 995, true),
    ] {
        let mut p = exact_plan::Plan::default();
        let name = "snow 雪<\\\"";
        let authored = "/assets/a.woff2";
        p.strings.push(name);
        p.strings.push(authored);
        p.faces.push(exact_plan::FacesRow {
            source: exact_plan::StrId(1),
            weight: a,
            weight_max: b,
            stretch_min: c,
            stretch_max: d,
            italic,
        });
        p.families.push(exact_plan::FamiliesRow {
            name: exact_plan::StrId(0),
            faces: exact_plan::FacesRange { start: 0, len: 1 },
        });
        let mut plan = crate::plan::Plan::new(&p);
        for found in [false, true] {
            if found {
                plan.facts.asset_urls = std::rc::Rc::new(
                    [("assets/a.woff2".to_string(), "assets/x.woff2".to_string())].into(),
                );
            }
            let url = crate::assets::url_for(&plan, authored);
            writeln!(
                fonts,
                "{}",
                serde_json::json!([
                    name,
                    authored,
                    url,
                    found,
                    a,
                    b,
                    c,
                    d,
                    italic,
                    font_faces(&plan)
                ])
            )
            .unwrap();
        }
    }
    std::fs::write(format!("{dir}/fonts.jsonl"), fonts).unwrap();
}

fn collect_controls() {
    use exact_plan::{BindingKind, BindingsRange, BindingsRow, Code, LooksRow, NodesId, NodesRow};
    use std::fmt::Write;
    let mut cases = String::new();
    for (state, id, value) in [
        (1, StyleId::Cursor, "pointer"),
        (2, StyleId::OutlineStyle, "solid"),
        (3, StyleId::PressCursor, "pointer"),
        (4, StyleId::PlaceholderColor, "#123456"),
        (3, StyleId::PressColor, "#abcdef"),
        (3, StyleId::PressBackgroundColor, "#fefefe"),
    ] {
        let mut p = exact_plan::Plan::default();
        p.strings.push(value);
        p.code = vec![2, 0, 0, 0, 0, 40].into();
        let b = BindingsRow {
            kind: BindingKind::Style,
            id: id as u16,
            expr: Code { offset: 0, len: 6 },
            written: true,
        };
        p.bindings.to_mut().push(b);
        let bindings = BindingsRange { start: 0, len: 1 };
        if state <= 2 {
            p.looks.push(LooksRow {
                node: NodesId(0),
                state,
                bindings,
            });
        }
        p.nodes.to_mut().push(NodesRow {
            node_type: 0,
            parent: None,
            arm: None,
            order: 0,
            handlers: Default::default(),
            bindings: if state > 2 {
                bindings
            } else {
                Default::default()
            },
            surface: None,
        });
        let plan = crate::plan::Plan::new(&p);
        let mut census = crate::census::Census::default();
        control_paint(&plan, &mut census).unwrap();
        let text = census.control_paint.get(&0).unwrap();
        let mut row = b;
        if let Some((_, property)) = part(id) {
            row.id = property as u16;
        }
        let val = crate::expr::constant(&plan, b.expr, &Default::default()).unwrap();
        let tuples = crate::mode::control_tuples(&plan, NodesId(0));
        let (css, _) = crate::mode::leaf(
            &plan,
            &row,
            &val,
            &tuples,
            &mut crate::census::Census::default(),
        )
        .unwrap();
        writeln!(
            cases,
            "{}",
            serde_json::json!([state, row.id, value, css.text, text])
        )
        .unwrap();
    }
    std::fs::write(
        format!("{}/controls.jsonl", std::env::var("TMPDIR").unwrap()),
        cases,
    )
    .unwrap();
}

#[test]
fn harvest_styles_vectors_names() {
    use std::fmt::Write;
    let mut names = String::new();
    for id in StyleId::ALL {
        let name = std::panic::catch_unwind(|| css_name(id)).ok();
        writeln!(names, "{}", serde_json::json!([id as u32, name])).unwrap();
    }
    std::fs::write(
        std::path::Path::new(&std::env::var("TMPDIR").unwrap()).join("names.jsonl"),
        names,
    )
    .unwrap();
}

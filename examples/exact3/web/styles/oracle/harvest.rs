// Included as a test-only child of projection::styles in a scratch workspace.
#[test]
fn harvest_styles_vectors() {
    collect_options();
    collect_styles();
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

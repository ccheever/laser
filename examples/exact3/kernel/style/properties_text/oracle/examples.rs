include!("properties_text_reference.inc");
fn emit(kind: u32, s: &str, t: &str, r: &[u8], w: &[u32]) {
    print!("properties_text ");
    for byte in [
        kind,
        s.len() as u32,
        t.len() as u32,
        r.len() as u32,
        w.len() as u32,
    ]
    .into_iter()
    .flat_map(u32::to_le_bytes)
    .chain(s.bytes())
    .chain(t.bytes())
    .chain(r.iter().copied())
    .chain(w.iter().copied().flat_map(u32::to_le_bytes))
    {
        print!("{byte:02x}")
    }
    println!()
}
fn pair(w: &mut Vec<u32>, n: u64) {
    w.extend([n as u32, (n >> 32) as u32])
}
fn vocab() {
    let mut all = vec![
        "",
        "none",
        "underline line-through",
        " line-through  underline ",
        "underline",
        "Line-Through UNDERLINE",
        "underline-line-through",
        "underline underline",
        "overline",
        "none underline",
        "x",
        " Y  proximity ",
        "both mandatory",
        "none mandatory",
        "block mandatory",
        "x y",
        "mandatory",
        "start center",
        "end end",
        "start center end",
        "pinch-zoom pan-y",
        "x\x0bmandatory",
        "x  y z",
        "end end ",
    ];
    let mut offset = 0;
    for v in TextDecorationLine::ALL {
        let name = v.name();
        let end = offset + name.len() as u32;
        emit(14, name, "", &[], &[0, v as u32, offset, end]);
        offset = end;
        all.push(name)
    }
    emit(
        14,
        "",
        "",
        &[],
        &[0, TextDecorationLine::ALL.len() as u32, 0, 0],
    );
    let mut offset = 0;
    for v in ScrollSnapType::ALL {
        let name = v.name();
        let end = offset + name.len() as u32;
        emit(14, name, "", &[], &[1, v as u32, offset, end]);
        offset = end;
        all.push(name)
    }
    emit(
        14,
        "",
        "",
        &[],
        &[1, ScrollSnapType::ALL.len() as u32, 0, 0],
    );
    let mut offset = 0;
    for v in ScrollSnapAlign::ALL {
        let name = v.name();
        let end = offset + name.len() as u32;
        emit(14, name, "", &[], &[2, v as u32, offset, end]);
        offset = end;
        all.push(name)
    }
    emit(
        14,
        "",
        "",
        &[],
        &[2, ScrollSnapAlign::ALL.len() as u32, 0, 0],
    );
    let mut offset = 0;
    for v in TouchAction::ALL {
        let name = v.name();
        let end = offset + name.len() as u32;
        emit(14, name, "", &[], &[3, v as u32, offset, end]);
        offset = end;
        all.push(name)
    }
    emit(14, "", "", &[], &[3, TouchAction::ALL.len() as u32, 0, 0]);
    for s in all {
        let mut w = vec![];
        for i in 0..4 {
            let id = lookup(i, s);
            w.push(id);
            w.push(if id == u32::MAX { 0 } else { flags(i, id) });
        }
        emit(0, s, "", &[], &w)
    }
}
fn fonts() {
    let mut inputs = [
        "",
        "normal",
        " NORMAL ",
        "normal xx",
        "'wght'",
        "'wght' 1",
        "'wght' 0",
        "'wght' 1.5",
        "'wght' .125",
        "'wght' -0",
        "'wght' 1e100",
        "'wght' 65534",
        "'wght' 65535",
        "'wght' 65536",
        "'wght' 9999999999999999",
        "'wght' 0, 'liga' 2, 'wght' 1",
        "\"wght\" 650, 'wdth' 87.5,\"GRAD\" -50",
        "'abcd' OFF",
        "'a\"bc' on",
        "'a\\\\bc' off",
        "'a\nbc'",
        "'abcd",
        "'abcde'",
        "'xyz'",
        "'🍏'",
        "'aébb'",
        "\"abcd\" /*xx*/ +1",
        "'abc\\64 ' \\6f n",
        "'wght' -1",
        "'wght' NaN",
        "'wght' 1.",
        "'wght' 1%",
        "'wght' +",
        "'wght' 1,",
        "'ab\\\r\ncd' 0",
        "'wght' 1e-45",
    ]
    .map(String::from)
    .to_vec();
    for n in [7, 8, 9, 15, 16, 17] {
        inputs.push(
            (0..n)
                .map(|j| format!("'a{j:03}' 65000"))
                .collect::<Vec<_>>()
                .join(","),
        )
    }
    for s in inputs {
        for axes in [false, true] {
            let (n, data, text, lookup) = font(&s, axes);
            if axes {
                if let Some(v) = FontVariations::parse(&s) {
                    assert_eq!(v.is_empty(), n == 0);
                }
            } else if let Some(v) = FontFeatures::parse(&s) {
                assert_eq!(v.is_empty(), n == 0);
            }
            let mut w = vec![n];
            pair(&mut w, lookup);
            w.extend(data);
            emit(if axes { 2 } else { 1 }, &s, &text, &[], &w)
        }
    }
    for n in [0, 1, 7, 8, 9, 10] {
        let list: Vec<_> = (0..n).map(|i| (0x77676874 + i, i as f32 - 3.)).collect();
        let result = FontVariations::from_axes(&list);
        let mut w = vec![result.axes().len() as u32];
        for (t, v) in list {
            w.extend([t, v.to_bits()])
        }
        for &(t, v) in result.axes() {
            w.extend([t, v.to_bits()])
        }
        emit(3, "", &result.css(), &[], &w)
    }
}
fn edits() {
    for (a, b) in [
        ("", ""),
        ("abc", "abc"),
        ("", "abc"),
        ("abc", ""),
        ("abc", "xabc"),
        ("abc", "abxc"),
        ("abc", "abcx"),
        ("abcdef", "abef"),
        ("abcdef", "abXYZef"),
        ("abcdef", "abXcdef"),
        ("x😀", "a😀"),
        ("a😀z", "a😎z"),
        ("a😀z", "😀z"),
        ("a😀z", "a😀😀z"),
        ("aaa", "a"),
        ("@usera", "@userb"),
        ("@usera", "x@usera"),
        ("@usera", ""),
        ("😀@usera end", "x😀@usera end"),
        ("😀@usera end", "😀@usera end!"),
        ("😀@usera end", "😀@usXera end"),
        ("😀@usera end", "😀@u end"),
        ("e\u{301}", "é"),
    ] {
        let edit = d::Edit::between(a, b);
        let old = a.encode_utf16().count() as u32;
        let mut w = vec![
            edit.start,
            edit.old_end,
            edit.new_end,
            old,
            b.encode_utf16().count() as u32,
        ];
        let mut src = d::Decorations {
            value: a.into(),
            spans: vec![],
        };
        for (i, (start, end)) in [
            (0, 1),
            (0, 6),
            (2, 8),
            (3, 6),
            (0, 999),
            (3, 3),
            (5, 1),
            (99, 100),
            (0, old),
            (1, old),
            (0, u32::MAX),
        ]
        .into_iter()
        .enumerate()
        {
            src.spans.push(d::Span {
                name: i.to_string(),
                range: d::Range { start, end },
            });
        }
        let result = src.resolve(b);
        w.push(result.provisional as u32);
        for i in (0..=8).chain([u32::MAX - 1, u32::MAX]) {
            w.extend([i, edit.boundary(i)])
        }
        for input in &src.spans {
            pair(&mut w, pack_range(input.range));
            pair(&mut w, input.range.clamped(old).map_or(0, pack_range));
            pair(
                &mut w,
                result
                    .spans
                    .iter()
                    .find(|v| v.name == input.name)
                    .map_or(0, |v| pack_range(v.range)),
            );
        }
        emit(4, a, b, &[], &w)
    }
}
fn numeric() {
    for (a, b, c) in [
        ("", "", ""),
        ("Infinity", "-0", "1"),
        ("-0", "0", "any"),
        ("0", "100", "ANY"),
        ("1", "10", "4"),
        ("8", "2", "3"),
        ("-5", "0", ".1"),
        ("1", "2", "0"),
        ("-1", "1", "-1"),
        ("1", "10", "0.5"),
        ("NaN", "inf", " 2 "),
        ("0", "10", "6"),
        ("-5", "6", "4"),
        ("\t-1 ", " 2", " any "),
    ] {
        for text in [
            "", "-0", "-9", "0", ".5", "1.5", "2.5", "3", "8", "10", "11", "99", "NaN",
        ] {
            let p = props([a, b, c, text]);
            let r = Range::of(&p);
            let t = Progress::of(&p);
            let x = exact_num::parse_f64(text)
                .ok()
                .filter(|v| v.is_finite())
                .unwrap_or(0.);
            let mut w = vec![a.len() as u32, b.len() as u32];
            for f in [
                r.min,
                r.max,
                r.step.unwrap_or(0.),
                x,
                r.sanitize(x),
                r.shown(&p),
                t.value,
                t.max,
                t.fraction(),
            ] {
                pair(&mut w, f.to_bits())
            }
            emit(5, &format!("{a}{b}{c}"), text, &[], &w)
        }
    }
}
fn controls() {
    for kind in [
        "text",
        "checkbox",
        "radio",
        "file",
        "button",
        "progress",
        "range",
        "date",
        "time",
        "datetime-local",
        "select",
        "search",
        "url",
        "tel",
        "email",
        "password",
        "SEARCH",
        "",
    ] {
        for (tag, role, node, value) in [
            ("", "", NodeType::Control, false),
            ("option", "switch", NodeType::Control, true),
            ("option", "", NodeType::Text, false),
            ("textarea", "heading", NodeType::Text, true),
        ] {
            let mut p = PropList::new();
            for (id, v) in [
                (PropId::Type, kind),
                (PropId::SemanticTag, tag),
                (PropId::AccessibilityRole, role),
            ] {
                p.set(id, v.into());
            }
            if value {
                p.set(PropId::Start, "".into());
            }
            let code = ctl::control_kind(node, &p);
            let mut w = vec![
                node as u32,
                value as u32,
                code.map_or(u32::MAX, |v| v as u32),
                ctl::is_option_node(node, &p) as u32,
            ];
            if let Some(c) = code {
                let (x, y) = ctl::default_control_size(c, 16.);
                w.extend([x.to_bits(), y.to_bits()]);
                for i in [
                    metric::MARK_SIZE,
                    metric::SWITCH_WIDTH,
                    metric::SWITCH_HEIGHT,
                    metric::RANGE_HEIGHT,
                ] {
                    w.push(style::metrics::length(i, 16., 16.).unwrap_or(0.).to_bits())
                }
            }
            emit(6, kind, role, tag.as_bytes(), &w);
            for level in [-1i64, 0, 1, 2, 3, 4, 5, i64::MAX] {
                p.set(PropId::Maxlength, level.into());
                let s = "x😀é🐕";
                let mut w = vec![];
                pair(&mut w, level as u64);
                pair(
                    &mut w,
                    ctl::text_maxlength(&p).map_or(u64::MAX, |v| v as u64),
                );
                w.push(ctl::limit_text(&p, s).len() as u32);
                emit(7, kind, tag, s.as_bytes(), &w)
            }
        }
    }
    for s in [
        "",
        " ",
        "\t\n",
        " aa  bb cc\n",
        "\n\tA\rB\x0cC  ",
        "A\u{a0}B",
        "a\x0bb",
        "🍏 x",
        "é  🔤\t界",
    ] {
        emit(8, s, &ctl::option_label(s), &[], &[])
    }
}
fn keys() {
    let mut p = PropList::new();
    for id in [
        PropId::TestId,
        PropId::Text,
        PropId::Disabled,
        PropId::TestId,
        PropId::AccessibilityRole,
        PropId::AccessibilityHeadingLevel,
        PropId::Href,
        PropId::Text,
        PropId::Disabled,
    ] {
        let mut w = vec![id as u32, p.contains(id) as u32, 0];
        w.extend(p.iter().map(|(id, _)| id as u32));
        p.set(id, 1i64.into());
        w[2] = p.iter().position(|(i, _)| i == id).unwrap() as u32;
        emit(9, "", "", &[], &w)
    }
    for role in ["heading", "Heading", "a", ""] {
        for n in [i64::MIN, -1, 0, 1, 2, 9, i64::MAX] {
            p.set(PropId::AccessibilityRole, role.into());
            p.set(PropId::AccessibilityHeadingLevel, n.into());
            p.set(PropId::Href, role.into());
            let mut w = vec![p.link().is_some() as u32];
            pair(&mut w, n as u64);
            pair(&mut w, p.heading().unwrap_or_default() as u64);
            emit(10, role, "", &[], &w)
        }
    }
}
fn mono() {
    for seed in (0..96)
        .map(|i| i * 83)
        .chain([0, 1, 2, 3, 4, 10, 15, 60, 1680, 3360, 5040, 6720, 8399])
    {
        for text in [
            "",
            "x",
            "  ",
            "a   b",
            "xx   ",
            "o    longword",
            "ab |  cd",
            "x|\n | y",
            "@",
            "@|@|word\n",
            "a\nb\nc",
            "a \n\u{200b} b",
            "ab|cd|e",
            "é 🦜",
            " |abc   |def\n",
            "abc  \n\n",
            "\tword\tlongword\n\n\n",
            "foo |@| bar",
            "a\x0cb\u{2000}c",
            " x\n\n ",
        ] {
            let (m, p, width, runs) = layout(text, seed);
            let (meta, s, data) = pack_fields(true, &m, &runs, &p, width);
            let actual = m.measure(&runs, &p, width);
            let mut w = floats(actual).to_vec();
            w.extend(meta);
            w.extend(data);
            emit(11, &s, "", &[], &w)
        }
    }
}
fn invalid_bounds() {
    let pairs = [(2., 1.), (f64::NAN, 0.), (0., f64::NAN)];
    if let Some(i) = std::env::args().nth(1) {
        let (min, max) = pairs[i.parse::<usize>().unwrap()];
        let r = Range {
            min,
            max,
            step: None,
        };
        std::panic::set_hook(Box::new(|e| {
            eprint!("{}", e.payload_as_str().unwrap());
            std::process::exit(77);
        }));
        let _ = r.sanitize(1.);
        std::process::exit(0);
    }
    for (i, (min, max)) in pairs.into_iter().enumerate() {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .arg(i.to_string())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(77));
        let msg = std::str::from_utf8(&out.stderr).unwrap();
        assert!(msg.starts_with("min > max, or either was NaN."));
        let mut w = vec![];
        pair(&mut w, min.to_bits());
        pair(&mut w, max.to_bits());
        emit(12, "", msg, &[], &w);
    }
}
fn changes() {
    let mut p = PropList::new();
    for (i, op) in [
        4i32, 1, 6, 2, 0, 3, 5, 4, -2, -2, -6, -1, 2, 6, 1, -4, -3, -5, -6, -2, -1, -7, 7,
    ]
    .into_iter()
    .enumerate()
    {
        let id = PropId::ALL[op.unsigned_abs() as usize];
        let val = if op < 0 {
            u32::MAX
        } else {
            71 * i as u32 + 1001
        };
        let mut w = vec![id as u32, val, p.len() as u32];
        for (key, v) in p.iter() {
            w.extend([key as u32, v.as_int().unwrap() as u32]);
        }
        let old = if op < 0 {
            p.remove(id)
        } else {
            p.set(id, (val as i64).into())
        };
        w.extend([
            p.len() as u32,
            old.map_or(u32::MAX, |v| v.as_int().unwrap() as u32),
        ]);
        for (key, v) in p.iter() {
            w.extend([key as u32, v.as_int().unwrap() as u32]);
        }
        emit(13, "", "", &[], &w);
    }
}
include!("pt_fields.inc");

fn text_rows() {
    use exact_kernel_style::mono_text::{FromStyleRows, Markup};
    let font = Monospace::default();
    emit(
        16,
        "",
        "",
        &[],
        &[
            font.advance_em.to_bits(),
            font.line_height_em.to_bits(),
            font.baseline_frac.to_bits(),
        ],
    );
    let mut parent = StyleProps::default();
    parent.font_size = 22.;
    parent.font_weight = 670;
    parent.font_style = FontStyle::Italic;
    parent.font_stretch = 83.5;
    parent.font_variation_settings = FontVariations::parse("'wght' 870,'wdth' 70").unwrap();
    parent.font_optical_sizing = FontOpticalSizing::None;
    parent.font_family = 123;
    parent.line_height = LineHeight::Number(1.75);
    parent.letter_spacing = -1.25;
    parent.font_variant_numeric = 3;
    parent.font_variant_ligatures = 5;
    parent.font_feature_settings = FontFeatures::parse("'liga' off,'tnum'").unwrap();
    parent.direction = Direction::Rtl;
    parent.text_align = TextAlign::End;
    parent.line_clamp = 5;
    parent.text_overflow = TextOverflow::Ellipsis;
    parent.overflow_wrap = OverflowWrap::Anywhere;
    parent.white_space = WhiteSpace::PreLine;
    parent.text_wrap_style = TextWrapStyle::Balance;
    parent.text_indent = 2.5;
    parent.hyphens = Hyphens::Auto;
    parent.text_box_trim = TextBoxTrim::TrimBoth;
    parent.text_box_edge = TextBoxEdge::CapAlphabetic;
    let mut last = StyleProps::default();
    last.font_size = 9.;
    last.line_height = LineHeight::Length(0.);
    let mut own = StyleProps::default();
    for i in 0..36 {
        own.text_align = TextAlign::ALL[i % 6];
        own.direction = Direction::ALL[(i / 6) % 2];
        own.line_height = [
            LineHeight::Normal,
            LineHeight::Number(0.75),
            LineHeight::Length(17.5),
        ][i % 3];
        let mut mask = StyleMask::EMPTY;
        let mut second = StyleMask::EMPTY;
        if i >= 12 {
            mask = StyleMask::ALL;
            if i >= 13 && i < 25 {
                mask = StyleMask::EMPTY;
                mask.set(TextStyle::ROWS[i - 13]);
            }
            if i >= 25 {
                second.set(
                    [
                        StyleId::FontSize,
                        StyleId::LineHeight,
                        StyleId::Direction,
                        StyleId::TextAlign,
                        StyleId::FontVariationSettings,
                        StyleId::FontFeatureSettings,
                        StyleId::LineClamp,
                        StyleId::WhiteSpace,
                        StyleId::TextBoxTrim,
                        StyleId::TextIndent,
                        StyleId::TextBoxEdge,
                    ][i - 25],
                );
            }
        }
        for para in [false, true] {
            let mut request = None;
            let inherit = |m, apply: &mut dyn FnMut(&StyleProps, StyleMask)| {
                assert!(request.replace(m).is_none());
                apply(&parent, mask);
                apply(&last, second);
            };
            let mut output = StyleProps::default();
            let t = if para {
                let p = Paragraph::from_rows(&own, inherit);
                if i < 12 {
                    assert_eq!(p, Paragraph::from_style(&own));
                }
                assert_eq!(p.markup, Markup::None);
                output.direction = p.direction;
                output.text_align = p.text_align;
                output.line_clamp = p.line_clamp;
                output.text_overflow = p.text_overflow;
                output.overflow_wrap = p.overflow_wrap;
                output.white_space = p.white_space;
                output.text_wrap_style = p.text_wrap_style;
                output.text_indent = p.text_indent;
                output.hyphens = p.hyphens;
                output.text_box_trim = p.text_box_trim;
                output.text_box_edge = p.text_box_edge;
                p.strut
            } else {
                let t = TextStyle::from_rows(&own, inherit);
                if i < 12 {
                    assert_eq!(t, TextStyle::from_style(&own));
                }
                t
            };
            assert!(!t.bold_text);
            output.font_size = t.font_size;
            output.font_weight = t.font_weight;
            output.font_style = t.font_style;
            output.font_stretch = t.font_stretch;
            output.font_variation_settings = t.font_variations;
            output.font_optical_sizing = t.font_optical_sizing;
            output.font_family = t.font_family;
            output.line_height = t.line_height.map_or(LineHeight::Normal, LineHeight::Number);
            output.letter_spacing = t.letter_spacing;
            output.font_variant_numeric = t.font_variant_numeric;
            output.font_variant_ligatures = t.font_variant_ligatures;
            output.font_feature_settings = t.font_features;
            let mut result = fields(&output);
            if !para {
                result[12..23].fill(0);
            }
            let mut words = vec![para as u32];
            for v in request
                .unwrap()
                .words
                .into_iter()
                .chain(mask.words)
                .chain(second.words)
                .chain(fields(&own))
                .chain(fields(&parent))
                .chain(fields(&last))
                .chain(result)
            {
                pair(&mut words, v);
            }
            emit(17, "", "", &[], &words);
        }
    }
}

fn extra_controls() {
    use style::metrics::{set_column, Column};
    for column in [
        Column::Web,
        Column::Ios,
        Column::Mac,
        Column::Neutral,
        Column::Material,
        Column::Terminal,
    ] {
        set_column(column);
        use ControlKind::*;
        for kind in [
            Checkbox,
            Switch,
            Radio,
            File,
            Select,
            Range,
            Date,
            Time,
            DateTimeLocal,
            Button,
            Progress,
            ProgressBar,
        ] {
            for em in [0., 13.25, 32.] {
                let (x, y) = ctl::default_control_size(kind, em);
                emit(
                    19,
                    "",
                    "",
                    &[],
                    &[
                        kind as u32,
                        column as u32,
                        em.to_bits(),
                        x.to_bits(),
                        y.to_bits(),
                    ],
                );
            }
        }
    }
    set_column(Column::Web);
}

fn typed_props() {
    let long = "界".repeat(1024);
    let mut list = PropList::new();
    for s in [
        "",
        "a",
        "界é",
        "12345678901234567890123",
        "123456789012345678901234",
        &long,
    ] {
        let v = PropValue::from(s);
        let PropValue::Str(ref text) = v else {
            unreachable!()
        };
        let cloned = v.clone();
        let heap = text.is_heap_allocated();
        if heap {
            assert_eq!(
                v.as_str().unwrap().as_ptr(),
                cloned.as_str().unwrap().as_ptr()
            );
        }
        assert_eq!(PropValue::from(s.to_string()), v);
        drop(v);
        emit(20, s, cloned.as_str().unwrap(), &[], &[heap as u32]);
    }
    let mut values = vec![
        PropValue::from("x"),
        true.into(),
        false.into(),
        3i64.into(),
        i64::MIN.into(),
        i64::MAX.into(),
        1.5f64.into(),
        (-0.0f64).into(),
        f64::from_bits(0x7ff8000012345678).into(),
    ];
    for v in values.drain(..) {
        let (tag, bits) = match &v {
            PropValue::Str(s) => (0, s.len() as u64),
            PropValue::Bool(b) => (1, *b as u64),
            PropValue::Int(i) => (2, *i as u64),
            PropValue::Float(f) => (3, f.to_bits()),
        };
        let mut words = vec![tag, v.kind() as u32];
        pair(&mut words, bits);
        for answer in [
            v.as_str().map(|s| s.len() as u64),
            v.as_bool().map(u64::from),
            v.as_int().map(|i| i as u64),
            v.as_float().map(f64::to_bits),
        ] {
            words.push(answer.is_some() as u32);
            pair(&mut words, answer.unwrap_or_default());
        }
        emit(21, "", "", &[], &words);
    }
    for (id, v) in [
        (PropId::TestId, "b".into()),
        (PropId::Text, "a".into()),
        (PropId::Disabled, true.into()),
    ] {
        list.set(id, v);
    }
    assert_eq!(list.str(PropId::Text), Some("a"));
    assert_eq!(list.bool(PropId::Disabled), Some(true));
    assert_eq!(list.set(PropId::Text, "c".into()), Some("a".into()));
    assert_eq!(list.remove(PropId::Disabled), Some(true.into()));
    assert_eq!(list.remove(PropId::Disabled), None);
    for clear in [false, true, true] {
        let count = list.len();
        if clear {
            list.clear();
        }
        emit(
            22,
            "",
            "",
            &[],
            &[
                count as u32,
                clear as u32,
                list.len() as u32,
                list.is_empty() as u32,
            ],
        );
    }
}

fn zero_lines() {
    for a in [0.0f32, -0.0] {
        for b in [0.0f32, -0.0] {
            let mut style = TextStyle::initial();
            style.line_height = Some(std::hint::black_box(a));
            let paragraph = Paragraph::initial(style);
            style.line_height = Some(std::hint::black_box(b));
            let run = TextRun::new("x", style);
            let actual = Monospace::default().measure(&[run], &paragraph, AxisOffer::MaxContent);
            println!("{}", actual.first_baseline.unwrap().to_bits());
        }
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--zeros") {
        return zero_lines();
    }
    for disabled in [true, false] {
        let c = ctl::Choice {
            view: u32::MAX,
            value: "界  text".to_owned(),
            label: "a different label".to_owned(),
            disabled,
        };
        let copy = c.clone();
        assert_eq!(copy, c);
        assert_ne!(copy.value.as_ptr(), c.value.as_ptr());
        assert_ne!(copy.label.as_ptr(), c.label.as_ptr());
    }
    changes();
    invalid_bounds();
    vocab();
    fonts();

    edits();
    numeric();
    controls();
    keys();
    mono();
    text_rows();
    for text in [
        "bad",
        "'bad'",
        "'a\nbb'",
        "'wght' -1",
        &(0..17)
            .map(|i| format!("'a{i:03}'"))
            .collect::<Vec<_>>()
            .join(","),
    ] {
        let error = FontFeatures::check(text).unwrap_err();
        emit(18, text, error, &[], &[font(text, false).0]);
    }
    extra_controls();
    typed_props();
}

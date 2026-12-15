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
            let (meta, s, data) = pack(&m, &runs, &p, width);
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
fn main() {
    changes();
    invalid_bounds();
    vocab();
    fonts();
    edits();
    numeric();
    controls();
    keys();
    mono();
}

include!("lengths_reference.inc");
use exact_kernel_style::style::roles;
fn pair(w: &mut Vec<u32>, a: u64) {
    w.extend([a as u32, (a >> 32) as u32]);
}
fn emit(mode: u32, s: &[u8], t: &[u8], w: &[u32]) {
    print!("lengths ");
    for byte in [mode, s.len() as u32, t.len() as u32, w.len() as u32]
        .into_iter()
        .chain(w.iter().copied())
        .flat_map(u32::to_le_bytes)
        .chain(s.iter().copied())
        .chain(t.iter().copied())
    {
        print!("{byte:02x}");
    }
    println!()
}
fn words(m: u32, s: &str, t: &str, w: &[u32]) {
    emit(m, s.as_bytes(), t.as_bytes(), w)
}
fn id(i: u32) -> StyleId {
    StyleId::from_bit(i).unwrap()
}
fn parse() {
    let mut cases = vec![
        "",
        "em",
        "rem",
        "éem",
        "\t -2e-1Rem ",
        "1.",
        "5.em",
        "1e3rem",
        "-em",
        "0Em",
        "0.1EM",
        "3.4028236e38rem",
        "1e-400em",
        "1e300rem",
        "\x0b2em\x0b",
        " 1rem",
        "1rem ",
        "-EXACT-title-1",
        "-exact-CAPTION-2",
        "-exact-titl-e1",
        "-exact-bod-y",
        "-exact-title-11",
        "-apple-system-body",
        "-exact-hairline",
        "-EXACT-HAIRLINE",
        "-exact-unknown",
        "-exact-",
        "min(-exact-body, 0px)",
        "min(22px, -exact-headline)",
        "MIN(-exact-body, 0.25px)",
        "min(-exact-title1,-2px)",
        "min(-exact-title1,1px",
        "min(1px,-exact-body,2px)",
        "min(1px,2px)",
        "min(-exact-body)",
        "min(-exact-title1,-exact-body)",
        "min(-exact-body,22px)",
        "1ch",
        "5px",
        "-0",
    ]
    .into_iter()
    .map(String::from)
    .collect::<Vec<_>>();
    for u in ViewportUnit::ALL {
        cases.push(format!("-2.5{}", u.name()));
        cases.push(format!("4E+2{}", u.name().to_ascii_uppercase()))
    }
    for t in TEXT_STYLES {
        cases.push(format!("-exact-{}", t.name));
        cases.push(t.alias.into());
        cases.push(format!("min(20px, -exact-{})", t.name))
    }
    for (name, _) in LENGTH_RAMPS {
        cases.push(format!("-exact-{name}"))
    }
    for s in cases {
        let mut w = Vec::new();
        // The combined length parser calls K internally. Also exercise
        // the original viewport-only entry through its own adapter.
        let viewport = match r::parse(&s) {
            Some((Unit::Viewport(u), n)) => Some((u, n.to_bits())),
            _ => None,
        };
        assert_eq!(
            exact_kernel_style::style::ks_length_viewport(&s),
            viewport,
            "{s:?}"
        );
        for v in [
            r::parse(&s),
            r::text_style(&s).map(|i| (Unit::TextStyle(i), 1.)),
            r::named_length(&s).map(|u| (u, 1.)),
        ] {
            pair(&mut w, packed(v))
        }
        words(0, &s, "", &w)
    }
    for bit in 0..256 {
        let row = id(bit);
        let mut w = vec![
            bit,
            r::admits_relative(row) as u32,
            r::pixels_only(row) as u32,
        ];
        for k in KINDS {
            w.push(theme::admits(k, row) as u32)
        }
        for text in [
            "1rem",
            "1em",
            "-exact-body",
            "-exact-hairline",
            "-exact-accessory-checkmark-width",
            "min(22px, -exact-headline)",
            "1vw",
            "-1rem",
        ] {
            let value = StyleValue::Text(text.into());
            w.push(code(r::of(row, &value)));
        }
        w.push(matches!(
            m::as_written(row, MetricValue::Text("auto")),
            Some(StyleValue::Auto)
        ) as u32);
        words(1, "", "", &w);
    }
    for row in [
        StyleId::FontSize,
        StyleId::Width,
        StyleId::LetterSpacing,
        StyleId::LineHeight,
        StyleId::StrokeWidth,
        StyleId::StrokeDashoffset,
        StyleId::Opacity,
        StyleId::BorderWidthTop,
    ] {
        for s in [
            "",
            "0",
            "-0",
            "0.0",
            "0.",
            "1",
            "1rem",
            "-1em",
            "2EM",
            "2px",
            "-3px",
            " 1.25pX ",
            "4vw",
            "3vmin",
            "3VH",
            "3vmax",
            "px",
            "1.px",
            "1e300px",
            "\x0b4px",
            "-exact-body",
            "min(20px,-exact-body)",
            "-exact-hairline",
            "0ch",
            "4ch",
            "a",
            "1%",
            "1e-600",
        ] {
            let px = style::ks_length_px(row, s);
            let mut w = vec![
                row.bit(),
                if let Ok(Some(StyleValue::Number(n))) = &px {
                    (*n as f32).to_bits()
                } else {
                    0
                },
                code(px),
            ];
            let y = r::prepare(row, &StyleValue::Text(s.into()));
            let rank = match &y {
                Ok((Some(_), _)) => 1,
                Ok((None, Some(StyleValue::Number(_)))) => 2,
                Ok((None, Some(StyleValue::Text(_)))) => 3,
                Ok((None, None)) => 0,
                Err(_) => 4,
                _ => 5,
            };
            w.push(rank);
            words(2, s, "", &w);
        }
    }
}
fn metrics() {
    for (i, mtr) in METRICS.iter().enumerate() {
        let name = format!("-exact-{}", mtr.name);
        let number = mtr.kind == MetricKind::Number;
        let mut w = vec![
            i as u32,
            m::named(&name).is_some() as u32,
            match mtr.kind {
                MetricKind::Length => 0,
                MetricKind::Number => 1,
                _ => 2,
            },
        ];
        for col in COLS {
            let v = match mtr.kind {
                MetricKind::Length => m::length_in(i, col, 7.25, 15.),
                MetricKind::Number => m::number_in(i, col),
                _ => None,
            };
            w.push(v.map_or(u32::MAX, f32::to_bits));
            if !number && mtr.kind == MetricKind::Style {
                let _ = m::of(StyleId::Width, &StyleValue::Text(name.as_str().into()));
            }
        }
        words(3, &name, "", &w)
    }
    for column in COLS {
        for neutral in [false, true] {
            roles::set_column(if neutral {
                roles::Column::Neutral
            } else {
                roles::Column::Apple
            });
            m::set_column(column);
            words(
                4,
                "",
                "",
                &[column as u32, neutral as u32, m::column() as u32],
            );
        }
    }
    roles::set_column(roles::Column::Apple);
    m::set_column(Column::Web);
    for row in [StyleId::Width, StyleId::Opacity] {
        for mv in [
            MetricValue::Number(-0.),
            MetricValue::Number(1.25),
            MetricValue::Em(2.),
            MetricValue::Rem(1.),
            MetricValue::Text("auto"),
            MetricValue::Text("unset"),
            MetricValue::Text("12.5%"),
            MetricValue::Text("5.%"),
            MetricValue::Text("-0%"),
            MetricValue::Text("no%"),
            MetricValue::Text("8% "),
            MetricValue::Text(""),
        ] {
            let (tag, v, t) = match mv {
                MetricValue::Number(v) => (0, v, ""),
                MetricValue::Text(t) => (1, 0., t),
                MetricValue::Em(v) => (2, v, ""),
                MetricValue::Rem(v) => (3, v, ""),
            };
            let mut w = vec![row.bit(), tag];
            pair(&mut w, v.to_bits());
            let (rank, n) = match m::as_written(row, mv) {
                None => (0, 0.),
                Some(StyleValue::Number(z)) => (1, z),
                Some(StyleValue::Text(_)) => (2, 0.),
                Some(StyleValue::Auto) => (3, 0.),
                Some(StyleValue::Percent(z)) => (4, z),
                _ => unreachable!(),
            };
            w.push(rank);
            pair(&mut w, n.to_bits());
            words(5, t, "", &w)
        }
    }
    let mut list = vec![
        Unit::Rem,
        Unit::Em,
        Unit::Hairline,
        Unit::Ramp(255),
        Unit::TextStyle(255),
        Unit::TextStyleAtMost(255),
    ];
    list.extend((0..LENGTH_RAMPS.len()).map(|i| Unit::Ramp(i as u8)));
    for i in 0..TEXT_STYLES.len() {
        list.push(Unit::TextStyle(i as u8));
        list.push(Unit::TextStyleAtMost(i as u8));
    }
    list.extend(ViewportUnit::ALL.into_iter().map(Unit::Viewport));
    let mut env = Env::default();
    env.viewport_width = 832.75;
    env.viewport_height = 411.25;
    for u in list {
        let (tag, index) = kind(&u);
        for root in [0., 12., 13., 16., 17.5, 29., 53., 64.] {
            let device = r::device_pixel(3.);
            let x = u.basis(root, 9., device, &env);
            let y = u.px(18., root, 9., device, &env);
            let text = u.capped_css(18.);
            let sample = match &u {
                Unit::Viewport(v) => v.basis(&env),
                _ => 0.,
            };
            words(
                6,
                "",
                &text,
                &[
                    tag,
                    index,
                    root.to_bits(),
                    device.to_bits(),
                    sample.to_bits(),
                    x.to_bits(),
                    y.to_bits(),
                ],
            );
        }
    }
    for i in (0..TEXT_STYLES.len() as u8).chain([255]) {
        for col in COLS {
            for root in [12., 16., 17.5, 55.] {
                let v = match r::text_style_leading(i, col, root) {
                    LineHeight::Normal => u32::MAX,
                    LineHeight::Number(n) => n.to_bits(),
                    _ => panic!(),
                };
                words(7, "", "", &[i as u32, col as u32, root.to_bits(), v]);
            }
        }
    }
    m::set_column(Column::Mac);
    roles::set_overrides(
        ["-exact-secondary-grouped-background", "-exact-separator"]
            .map(|name| (roles::role(name).unwrap(), ColorValue::Fixed(Color(12))))
            .to_vec(),
    );
    for name in ["grouped-card-fill", "grouped-separator", "grouped-row-gap"] {
        let text = format!("-exact-{name}");
        let result = m::of(StyleId::Width, &StyleValue::Text(text.into())).flatten();
        let code = match result {
            Some(StyleValue::Text(v)) => match v.as_ref() {
                "-exact-secondary-grouped-background" => 1,
                "-exact-separator" => 2,
                _ => 0,
            },
            _ => 0,
        };
        words(8, name, "", &[code])
    }
    roles::set_overrides(vec![]);
    m::set_column(Column::Web);
}
fn emit_wire(id: StyleId, bytes: &[u8]) {
    let (result, out) = wire(bytes, id);
    let mut w = vec![id.bit()];
    w.extend(result);
    emit(9, bytes, &out, &w)
}
fn wire_cases() {
    for row in [
        StyleId::FontSize,
        StyleId::LineHeight,
        StyleId::BorderWidthTop,
        StyleId::LetterSpacing,
        StyleId::Width,
        StyleId::Opacity,
        StyleId::ContainIntrinsicHeight,
    ] {
        for (tag, index) in [
            (0, 0),
            (1, 0),
            (2, 0),
            (2, 10),
            (2, 11),
            (3, 0),
            (4, 0),
            (4, 6),
            (4, 7),
            (5, 0),
            (5, 10),
            (5, 11),
            (6, 0),
            (6, 9),
            (6, 10),
            (6, 255),
            (8, 0),
            (255, 0),
        ] {
            for n in [
                0.,
                -0.,
                1.,
                -1.,
                2.,
                f32::INFINITY,
                f32::NAN,
                f32::MAX,
                f32::from_bits(1),
            ] {
                let mut b = vec![1, 0];
                b.extend(row.bit().to_le_bytes());
                b.push(tag);
                if matches!(tag, 2 | 4 | 5 | 6) {
                    b.push(index)
                }
                b.extend(n.to_le_bytes());
                if n == 1. && row == StyleId::FontSize && index == 0 {
                    for len in 0..b.len() {
                        emit_wire(row, &b[..len])
                    }
                }
                emit_wire(row, &b)
            }
        }
    }
    for b in [
        &[0, 0][..],
        &[1, 0, 1, 0, 0, 0],
        &[2, 0],
        &[255, 255],
        &[1, 0, 0, 1, 0, 0],
        &[1, 0, 0, 0, 0, 0, 7],
    ] {
        emit_wire(StyleId::Width, b)
    }
}
fn families() {
    for s in [
        "",
        " ",
        "1rpx",
        "italic 1RPX/14px Family",
        "0rEm",
        "1Rem",
        "1.5rrEm",
        "12px",
        "-.5Em",
        "1em/",
        "1px/2/3",
        "16px/20px",
        "italic 600 -exact-body/1.35 #12",
        "italic 600 1rEm /1.4 Inter",
        "600 1rem \"Inter\", sans-serif",
        "300 italic 1EM/1.30  Georgia, serif ",
        "\titalic\u{2000}1px \"A,B\" ",
        "-APPLE-SYSTEM-body",
        "-EXACT-",
        "Italic 12px",
        "italic italic 12px",
        "1 2 1px",
        "+65535 1px",
        "65536 1px",
        "+ -exact-body",
        "Inter",
        "1.px",
        "1.1px",
        "NaNpx",
        "+inFem",
        "01 2e3px",
        "12px/abc/123",
        "1px 界",
        "1pX/0",
        "-2rem/1.125 #2",
        "#0",
        " #65535 ",
        "#65536",
        "#+7",
        "#-1",
        "#",
        "# 10",
        "＃2",
    ] {
        let mut w = vec![ty::family(s).map_or(u32::MAX, |v| match v {
            StyleValue::Number(n) => n as u32,
            _ => unreachable!(),
        })];
        if let Some(p) = ty::parts(s) {
            for field in [p.style, p.weight, Some(p.size), p.leading, p.family] {
                if let Some(x) = field {
                    let start = (x.as_ptr() as usize - s.as_ptr() as usize) as u32;
                    w.extend([start, start + x.len() as u32]);
                } else {
                    w.extend([u32::MAX; 2])
                }
            }
        }
        words(10, s, "", &w);
        for i in [64, 65, 66, 67, 68, 69, 70] {
            projected(5, id(i), s, ty::part(id(i), s));
        }
        for kind in [Kind::Length, Kind::Type, Kind::Family] {
            for reply in [None, Some(0), Some(9), Some(65535)] {
                let called = std::cell::Cell::new(None);
                let result = ty::entry(kind, s, |q| {
                    let at = (q.as_ptr() as usize - s.as_ptr() as usize) as u32;
                    assert!(called.replace(Some([at, at + q.len() as u32])).is_none());
                    reply
                });
                let [a, b] = called.get().unwrap_or([u32::MAX; 2]);
                words(
                    21,
                    s,
                    result.as_deref().unwrap_or(""),
                    &[
                        kind as u32,
                        reply.map_or(65536, u32::from),
                        a,
                        b,
                        result.is_some() as u32,
                    ],
                );
            }
        }
    }
    for s in [
        "",
        "a",
        "A, B",
        "A,,B,",
        ",",
        "a  B",
        "system-ui, \"georgia\"",
        "-apple-system, Georgia",
        "\"serif\"",
        "serif",
        "'SANS-Serif', sans-serif",
        "\"A,B\", serif",
        "\"A,B\"",
        "ui-rounded,ui-serif,UI-MONOSPACE,Ui-Sans-Serif",
        "a , \"\", b",
        "'',' '",
        "'a,\"b' , Serif",
        "-Apple-System,monospace, UI-Rounded",
        " a\u{2000},b , 'c,d",
        " \u{2000}界, Écho",
        "'A,B', 'C,D',E",
        "abc'def','q'",
        "\"",
        "'a\"",
        "ui-sans",
        "a\"b,c\"d",
        "  \"A  B\"   ",
    ] {
        let mut w = vec![];
        let mut payload = String::new();
        for (family, name) in ty::family_members(s) {
            w.extend([family as u32, name.len() as u32]);
            payload += &name
        }
        let key = ty::family_key_of(s);
        let members = ty::family_members(s);
        assert_eq!(
            key,
            ty::family_key(members.iter().map(|(f, name)| (*f, name.as_str())))
        );
        payload += &key;
        words(11, s, &payload, &w)
    }
}
fn expressions() {
    let base = scale::names().collect::<Vec<_>>();
    for name in &base {
        for col in COLS {
            let row = scale::row(name).unwrap();
            let v = scale::cell(row, col).value;
            let (tag, n) = match v {
                ScaleValue::Px(n) => (0, n),
                ScaleValue::Cells(n) => (1, n),
                ScaleValue::Full => (2, 0.),
            };
            let mut w = vec![col as u32, tag];
            pair(&mut w, n.to_bits());
            for (_, c) in scale::COLUMNS {
                w.push((scale::cell(row, c) == scale::cell(row, col)) as u32)
            }
            assert_eq!(scale::substitute(name, col), Some(scale::css(v)));
            words(12, name, &scale::css(v), &w);
        }
    }
    for target in [
        "ios", "tvos", "visionos", "watchos", "macos", "mac", "web", "linux", "windows", "android",
        "terminal", "x", "IOS", "web ", "",
    ] {
        let n = scale::column_for(target).map_or(0, |v| {
            scale::COLUMNS.iter().find(|pair| pair.0 == v).unwrap().1 as u32
        });
        words(13, target, "", &[n])
    }
    for s in [
        "",
        " ",
        "0",
        "1",
        "4px",
        "-0px",
        "4PX",
        "1.px",
        "a.px",
        "1e2px",
        "px",
        "1ch",
        "radius.sm",
        "space.md",
        "space.xl",
        "space.xs",
        "space.lg,space.md",
        "min(space.lg, space.md * 3, space.lg)",
        "calc(space.md2 + x.space.md)",
        "space.md space.md",
        "scale",
        "calc(scale)",
        "calc(1scale)",
        "calc(.scale)",
        "calc(space.md * 2 + 4px)",
        "calc(space.md + 0.1px)",
        "0 calc(space.md / 7) black",
        "calc(space.xl + 2px)",
        "calc( 2.5em / scale )",
        "MIN(space.md, 2px)",
        "max(space.md,space.xs)",
        "clamp(0px,space.md,20px)",
        "inset 0 space.md 4px black",
        "calc(space.md + space.lg) rgb(0, 1, 2), 0px space.xs",
        "calc(1px) space.lg, space.md",
        "var(space.md)",
        "red(space.md)",
        "calc(",
        "max()",
        "calc (scale)",
        "calc(_a-b.c + scale)",
        "scale(1px)",
        "calc(45scale + scale)",
        "calc(1em + 4px)",
        "calc(space.md * -1)",
        "space.md\u{2000}space.xs,,,space.lg",
        "),space.xs",
        "calc(foo(space.md))",
        "calc(scale + 1px) ",
        "calc(0.5*scale)",
        "cAlC( space.MD )",
        "a.space.xs",
        "a\0space.xs",
        "space.md-3",
        "calc(x + space.md + space.md)",
        "max(calc(space.md + 1px), space.lg)",
    ] {
        let mut w = vec![
            scale::row(s).map_or(u32::MAX, |v| {
                base.iter().position(|x| *x == v.name).unwrap() as u32
            }),
            scale::is_length_item(s) as u32,
        ];
        w.extend(
            scale::named_in(s)
                .iter()
                .map(|v| base.iter().position(|x| x == v).unwrap() as u32),
        );
        words(14, s, "", &w);
        for mode in 0..3 {
            let mut calls = vec![];
            let result = joined(s, mode, &mut calls);
            let mut data = Vec::new();
            let mut w = vec![
                mode,
                result.as_ref().map_or(u32::MAX, |v| v.len() as u32),
                calls.len() as u32,
            ];
            for name in calls {
                let val = supply(&name);
                w.extend([
                    name.len() as u32,
                    val.as_ref().map_or(u32::MAX, |v| v.len() as u32),
                ]);
                data.extend(name.bytes());
                if let Some(v) = val {
                    data.extend(v.bytes())
                }
            }
            // Supply the stock calc answer for a requested shadow fold.
            let mut results = vec![];
            if mode == 2 {
                let mut depth = 0u32;
                let mut start = 0;
                for (i, c) in s.char_indices().chain([(s.len(), ',')]) {
                    match c {
                        '(' => depth += 1,
                        ')' => depth = depth.saturating_sub(1),
                        _ if depth == 0 && (c.is_whitespace() || c == ',') => {
                            let item = &s[start..i];
                            if scale::is_length_item(item) && !scale::named_in(item).is_empty() {
                                let value = scale::substitute_with(item, supply)
                                    .and_then(|e| scale::fold(&format!("calc({e})")));
                                results.push(value.map_or(u32::MAX, f32::to_bits));
                                if value.is_none() {
                                    break;
                                }
                            }
                            start = i + c.len_utf8()
                        }
                        _ => (),
                    }
                }
            }
            w.extend(results);
            if let Some(v) = result {
                data.extend(v.bytes())
            }
            emit(15, s.as_bytes(), &data, &w)
        }
    }
}
fn themes() {
    for i in 0..=255u8 {
        words(
            16,
            "",
            "",
            &[i as u32, Kind::of(i).map_or(u32::MAX, |k| k as u32)],
        )
    }
    for (name, query) in [
        ("Ink", "ink"),
        ("Ink", "Ink"),
        ("ink", " Ink "),
        ("ink", "ink"),
        ("a b", "a b"),
        ("", ""),
        ("a#", "a#"),
        ("f(x)", "F(x)"),
        ("x( 1)", "x( 1)"),
        ("ink", "other"),
        ("É", "é"),
        ("犬", "犬"),
        ("space.xs", "space.xs"),
        ("Ink-space.lg\x0b", "space.lg\x0b"),
    ] {
        for kind in [Kind::Color, Kind::Length, Kind::Type] {
            for role in [false, true] {
                let _scope = theme::bind(&theme::kinded([(name, "42px", role, kind, false)]));
                let nested = theme::resolved(query, |_| theme::resolved(query, |_| 1));
                assert!(nested.flatten().is_none());
                let measured = theme::measure(query, |_, _| true);
                let mut w = vec![
                    kind as u32,
                    role as u32,
                    theme::names(query) as u32,
                    theme::declared(query).is_some() as u32,
                    nested.is_some() as u32,
                    measured.is_some() as u32,
                ];
                pair(&mut w, theme::name_bit(name));
                words(17, name, query, &w);
            }
        }
    }
    for (name, value, kind) in [
        ("space.md", "space.md", Kind::Length),
        ("step", "space.lg", Kind::Length),
        ("step", "calc(space.md * 2)", Kind::Length),
        ("step", "calc(4px + 2px)", Kind::Length),
        ("shade", "0 space.md black", Kind::BoxShadow),
        ("shade", "space.md 0 gray", Kind::TextShadow),
        ("plain", "b", Kind::Type),
        ("step", "14px", Kind::Length),
    ] {
        let _scope = theme::bind(&theme::kinded([(name, value, false, kind, false)]));
        let (result, seen) = theme::recorded(|| theme::measure(name, |_, _| true));
        let (_, output) = result.unwrap();
        let mut w = vec![
            kind as u32,
            seen.len() as u32,
            output.len() as u32,
            value.len() as u32,
        ];
        let mut data = String::from(value);
        data += &output;
        for n in seen {
            w.push(n.len() as u32);
            data += &n
        }
        for alternate in [
            scale::text(value),
            scale::evaluate(value, Column::Web).map(|v| format!("{}px", exact_num::Shortest32(v))),
            scale::fold_lengths(value, scale::text),
        ] {
            let v = alternate.unwrap_or_default();
            w.push(v.len() as u32);
            data += &v;
        }
        words(18, name, &data, &w);
    }
}
fn resolved_rows() {
    let mut dst = r::Relative::default();
    let mut src = r::Relative::default();
    dst.put(StyleId::Height, Some((Unit::Rem, 2.0)));
    src.put(StyleId::Width, Some((Unit::Em, 3.0)));
    assert_ne!(dst, src);
    dst.copy(&src, StyleMask::of(StyleId::Width));
    assert_eq!(dst, dst.clone());
    assert_eq!(dst.get(StyleId::Width), Some((Unit::Em, 3.0)));
    assert_eq!(dst.get(StyleId::Height), Some((Unit::Rem, 2.0)));
    let mut expected = StyleProps::default();
    expected
        .set_dynamic(StyleId::LineHeight, &StyleValue::Text("17px".into()))
        .unwrap();
    let mut style = StyleProps::default();
    style
        .set_dynamic(StyleId::LineHeight, &StyleValue::Text("2em".into()))
        .unwrap();
    let keep = style.relative.get(StyleId::LineHeight);
    assert!(keep.is_some());
    assert!(style.set_resolved(StyleId::LineHeight, 17.0));
    assert_eq!(
        style.get(StyleId::LineHeight),
        expected.get(StyleId::LineHeight)
    );
    assert_eq!(style.relative.get(StyleId::LineHeight), keep);
    assert!(!style.set_resolved(StyleId::LineHeight, 17.0));
}

fn moves() {
    let mut live = r::Relative::default();
    for (i, op) in [
        64i32, 22, 50, 20, 23, 255, 70, 69, -23, 69, -64, -64, -20, -255, 22, 40, -22,
    ]
    .into_iter()
    .enumerate()
    {
        let key = id(op.unsigned_abs());
        let mut w = vec![key.bit(), live.iter().count() as u32];
        for (id, _, n) in live.iter() {
            w.extend([id.bit(), n.to_bits()])
        }
        let old = live.get(key);
        let new = (op >= 0).then_some((Unit::Rem, i as f32));
        w.extend([
            old.map_or(u32::MAX, |(_, n)| n.to_bits()),
            new.as_ref().map_or(u32::MAX, |(_, n)| n.to_bits()),
        ]);
        live.put(key, new);
        w.push(live.iter().count() as u32);
        for (id, _, n) in live.iter() {
            w.extend([id.bit(), n.to_bits()])
        }
        words(19, "", "", &w);
    }
}
fn main() {
    resolved_rows();
    reads();
    streams();
    scale_extensions();
    selections();
    moves();
    parse();
    metrics();
    wire_cases();
    families();
    expressions();
    themes();
}

fn projected(kind: u32, row: StyleId, s: &str, v: Option<StyleValue<'_>>) {
    let mut w = vec![kind, row.bit()];
    match v {
        None => words(20, s, "", &[kind, row.bit(), 0]),
        Some(StyleValue::Number(n)) => {
            w.push(1);
            pair(&mut w, n.to_bits());
            words(20, s, "", &w)
        }
        Some(StyleValue::Text(t)) => words(20, s, &t, &[kind, row.bit(), 2]),
        other => panic!("{other:?}"),
    }
}

fn selections() {
    for column in COLS {
        m::set_column(column);
        for (i, metric) in METRICS.iter().enumerate() {
            let name = format!("-exact-{}", metric.name);
            let mut w = vec![i as u32, column as u32, m::text(&name).is_some() as u32];
            let v = m::of(StyleId::Width, &StyleValue::Text(name.as_str().into()));
            let (tag, n) = match v {
                None => (u32::MAX, 0.),
                Some(None) => (0, 0.),
                Some(Some(StyleValue::Number(n))) => (1, n),
                Some(Some(StyleValue::Text(t))) => {
                    assert_eq!(Some(t.as_ref()), m::text(&name));
                    (2, 0.)
                }
                Some(Some(StyleValue::Auto)) => (3, 0.),
                Some(Some(StyleValue::Percent(n))) => (4, n),
                _ => unreachable!(),
            };
            w.push(tag);
            pair(&mut w, n.to_bits());
            words(22, &name, "", &w);
        }
    }
    m::set_column(Column::Web);
    for (kind, row, value) in [
        (Kind::Length, StyleId::Width, "42"),
        (Kind::Length, StyleId::FontSize, "16px"),
        (Kind::Type, StyleId::FontSize, "italic 600 12px #42"),
        (Kind::Family, StyleId::FontFamily, " #65535 "),
        (Kind::Number, StyleId::Opacity, " 0.125 "),
        (Kind::Number, StyleId::FontWeight, " 500 "),
        (Kind::Number, StyleId::LineHeight, "bad"),
        (Kind::BoxShadow, StyleId::BoxShadow, "1px 2px black"),
        (Kind::Number, StyleId::FontSize, "42"),
        (Kind::Family, StyleId::FontFamily, "#65536"),
    ] {
        for varies in [false, true] {
            let _guard = theme::bind(&theme::kinded([("query", value, false, kind, varies)]));
            let (result, names) =
                theme::recorded(|| theme::measured(row, &StyleValue::Text("query".into())));
            words(
                23,
                "",
                "",
                &[
                    kind as u32,
                    row.bit(),
                    varies as u32,
                    row.inherited() as u32,
                    names.len() as u32,
                ],
            );
            if !names.is_empty() {
                projected(kind as u32, row, value, result)
            }
        }
    }
}

fn scale_extensions() {
    use scale::ScaleSource::*;
    for row in scale::SCALE {
        for col in COLS {
            let cell = scale::cell(row, col);
            assert_eq!(scale::of(row.name, col), Some(cell.value));
            let (tag, name, why) = match cell.source {
                Metric(m) => (0, m, ""),
                Stretch { metric, why } => (1, metric, why),
                Measured(id) => (2, id, ""),
                Guideline(id) => (3, id, ""),
                Full => (4, "", ""),
                Terminal => (5, "", ""),
            };
            words(
                24,
                &format!("{name}{why}"),
                &scale::source(cell),
                &[tag, name.len() as u32],
            );
        }
    }
    for text in [
        "",
        "12px",
        "0",
        "calc(0px)",
        "calc(1.25px + 3px)",
        "calc(33554431px)",
        "calc(33554430px)",
        "calc(33554432px)",
        "calc(-33554432px)",
        "calc(-0px)",
        "calc(2rem)",
        "calc(3vw)",
        "calc(2ch)",
        "min(12px,4px)",
        "calc(2px / 0)",
        "calc(20%)",
        "calc(2px + 5%)",
        "clamp(2px, 1cm, 99px)",
        "calc(2px * 2px)",
        "calc(2px+4px)",
        "calc(100% - 100% + 1px)",
        "calc(1in / 2)",
        "calc(4px + )",
    ] {
        words(
            25,
            text,
            "",
            &[scale::fold(text).map_or(u32::MAX, f32::to_bits)],
        );
    }
}

fn stream(bytes: &[u8]) {
    let mut style = StyleProps::default();
    for row in [
        StyleId::Width,
        StyleId::FontSize,
        StyleId::LineHeight,
        StyleId::LetterSpacing,
    ] {
        style.mask.set(row);
    }
    let mut reader = Reader::new(bytes);
    let status = match r::wire::decode(&mut style, &mut reader) {
        Ok(()) => 1,
        Err(DecodeError::InvalidRelativeLength) => 0,
        Err(DecodeError::InvalidComparison) => 3,
        Err(DecodeError::Truncated { needed, available }) => {
            4 | ((needed as u32) << 8) | ((available as u32) << 16)
        }
        x => panic!("{x:?}"),
    };
    let mut w = Writer::new();
    r::wire::encode(&style.relative, &mut w);
    emit(26, bytes, w.as_slice(), &[status, reader.position() as u32]);
}
fn streams() {
    for s in [
        "1rem",
        "2em",
        "min(-exact-body, 31px)",
        "min(1rem, clamp(12px, 3vw, 22px))",
        "calc(1rem + 2px)",
    ] {
        let mut style = StyleProps::default();
        for (row, value) in [
            (StyleId::Width, "2em"),
            (StyleId::FontSize, s),
            (StyleId::LetterSpacing, "-1.25em"),
        ] {
            style
                .set_dynamic(row, &StyleValue::Text(value.into()))
                .unwrap();
        }
        let mut writer = Writer::new();
        r::wire::encode(&style.relative, &mut writer);
        let b = writer.into_vec();
        for n in 0..=b.len() {
            stream(&b[..n])
        }
        let mut bad = b.clone();
        let last = bad.len() - 9;
        for row in [0u8, 63, 64, 65, 255] {
            bad[last] = row;
            stream(&bad);
        }
    }
    for text in [
        "calc(3px)",
        "calc(-1px)",
        "calc(1rem + 2px)",
        "min(2vw, 12px)",
    ] {
        let result = r::prepare(StyleId::FontSize, &StyleValue::Text(text.into())).unwrap();
        let v = match result.1.unwrap() {
            StyleValue::Number(n) => n as f32,
            _ => unreachable!(),
        };
        words(27, text, "", &[result.0.is_some() as u32, v.to_bits()]);
    }
}

fn reads() {
    theme::take_named();
    assert!(!theme::bound());
    let _scope = theme::declarations([
        ("A", "red", true),
        ("B", "blue", false),
        ("犬", "green", false),
    ]);
    assert!(theme::bound());
    let mut previous = 0;
    for keys in ["A", "aAB犬BA", "犬B犬A", "BBB", ""] {
        let (bits, names) = theme::recorded(|| {
            for c in keys.chars() {
                theme::resolved(&c.to_string(), |_| ()).unwrap()
            }
            theme::take_named()
        });
        let mut w = vec![];
        pair(&mut w, bits);
        pair(&mut w, previous);
        let mut all = String::new();
        for n in names {
            all.push_str(&n);
            w.push(all.len() as u32)
        }
        words(28, keys, &all, &w);
        theme::resolved("B", |_| ()).unwrap();
        previous = theme::name_bit("B");
    }
    assert_eq!(theme::take_named(), previous);
    assert_eq!(theme::take_named(), 0);
    {
        let _inner = theme::declarations([]);
        assert!(!theme::bound());
    }
    assert!(theme::bound());
    let _names = theme::bind(&theme::kinded([
        ("x", "red", false, Kind::Color, false),
        ("x", "14px", false, Kind::Length, true),
        ("x", "24px", false, Kind::Length, false),
    ]));
    assert_eq!(
        theme::measure("x", |_, varies| !varies).unwrap().1.as_ref(),
        "24px"
    );
}

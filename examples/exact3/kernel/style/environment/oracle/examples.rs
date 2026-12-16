use exact_kernel_style::{
    error::StyleValueError,
    style::{cells, env},
    Dimension, Env, Rect, SegmentVar, StyleId, StyleValue,
};
fn emit(tag: u32, args: &[u32], s: &str, answer: &str) {
    emit_bytes(tag, args, s.as_bytes(), answer)
}
fn emit_bytes(tag: u32, args: &[u32], s: &[u8], answer: &str) {
    let mut bytes = vec![];
    for v in [tag, s.len() as u32, answer.len() as u32]
        .iter()
        .chain(args)
    {
        bytes.extend(v.to_le_bytes());
    }
    bytes.resize(52, 0);
    bytes.extend(s);
    bytes.extend(answer.as_bytes());
    print!("environment ");
    for b in bytes {
        print!("{b:02x}")
    }
    println!();
}
fn rule(s: &str) {
    let n = match env::parse(s) {
        Err(e) => e as u32 + 1,
        Ok(None) => 0,
        Ok(Some(Dimension::Env(e, _))) => 0x05000000 | ((e as u32) << 8),
        Ok(Some(Dimension::Region(r, e, _))) => 0x06000000 | ((r as u32) << 16) | ((e as u32) << 8),
        Ok(Some(Dimension::Segment(v, x, y, _))) => {
            0x07000000 | ((v as u32) << 16) | ((y as u32) << 8) | x as u32
        }
        Ok(Some(Dimension::Compare(_))) => {
            0x09000000
                | ((env::TitleBarVar::from_name(
                    s.trim()
                        .strip_prefix("env(")
                        .unwrap()
                        .strip_suffix(')')
                        .unwrap()
                        .trim(),
                )
                .unwrap() as u32)
                    << 16)
        }
        other => panic!("{other:?}"),
    };
    emit(
        0,
        &[env::linked() as u32, n, env::reads_local_region(s) as u32],
        s,
        "",
    )
}
fn row(i: StyleId, s: &str, text: bool) {
    let value = if text {
        StyleValue::Text(s.to_owned().into())
    } else {
        StyleValue::Number(12.)
    };
    let (op, bits, result) = match cells::of(i, &value) {
        Ok(None) => (0, 0, String::new()),
        Ok(Some(StyleValue::Number(n))) => (1, (n as f32).to_bits(), String::new()),
        Ok(Some(StyleValue::Text(v))) => (2, v.len() as u32, v.to_string()),
        Err(StyleValueError::WrongKind { style, expected }) => {
            assert_eq!(style, i);
            (
                match expected {
                    "no length: `ch` and `lh` are lengths" => 3,
                    "px: `ch` and `lh` are not built on this row" => 4,
                    "a nonnegative length" => 5,
                    _ => panic!("{expected}"),
                },
                0,
                expected.to_owned(),
            )
        }
        other => panic!("{other:?}"),
    };
    emit(
        1,
        &[
            i as u32,
            text as u32,
            cells::parse(s).map_or(u32::MAX, f32::to_bits),
            op,
            bits,
        ],
        s,
        &result,
    );
}
fn main() {
    local_probe();
    assert!(matches!(
        exact_kernel_style::style::probe_term("env(safe-area-inset-left)"),
        Ok(Dimension::Env(env::Edge::Left, 0.))
    ));
    assert_eq!(Env::default().root_font_size.to_bits(), 16f32.to_bits());
    copied_fonts();
    readers();
    browser_cases();
    labels();
    snapshots();
    emit(12, &[cells::COLUMN.to_bits(), cells::ROW.to_bits()], "", "");
    spaces();
    comparison_spaces();
    rule("env(safe-area-inset-xx)");
    names();
    for linked in [false, true] {
        if linked {
            env::link()
        }
        measures(linked);
        for s in [
            "",
            "ENV(",
            "env(",
            "env()",
            "env(  )",
            "env(x)",
            "env(safe-area-inset-right o)",
            "env(safe-area-inset-top) x",
            "env(titlebar-area-x 0)",
            "var(--exact-readable-content-inset-x)",
            "--exact---exact-safe-area-corners-inset-",
            "--exact-",
            "env(viewport-segment-unknown 1 2)",
            "env(viewport-segment-width)",
            "env(viewport-segment-right 2)",
            "env(viewport-segment-bottom 2 3 4)",
            "env(\tviewport-segment-height\u{3000}0 0)\n",
            "env(viewport-segment-width 0 15)",
        ] {
            rule(s)
        }
        for v in SegmentVar::ALL {
            for x in [
                "0",
                "1",
                "9",
                "15",
                "16",
                "000000001",
                "+14",
                "-1",
                "+",
                "00015",
                "16x",
                "4294967296",
                "9999999999999999999999",
                "/",
                "0:",
                "ç",
            ] {
                rule(&format!(" env(viewport-segment-{} {x} +1) ", v.name()));
                rule(&format!("env(viewport-segment-{} 0 {x})", v.name()));
            }
            for plus in [
                0.,
                -0.,
                0.1,
                -100.,
                f32::MAX,
                f32::from_bits(1),
                f32::INFINITY,
                f32::NAN,
            ] {
                let mut css = String::new();
                env::css(v, 10, 255, plus, &mut css);
                emit(
                    2,
                    &[linked as u32, v as u32, 10, 255, plus.to_bits()],
                    "",
                    &css,
                )
            }
        }
        for v in env::TitleBarVar::ALL {
            rule(&format!("env(titlebar-area-{})", v.name()))
        }
        for e in env::Edge::ALL {
            rule(&format!("env(safe-area-inset-{})", e.name()));
            for r in env::Region::ALL {
                rule(&format!("env({}{})", r.prefix(), e.name()));
                rule(&format!("var(-{}{})", r.prefix(), e.name()));
            }
        }
    }
    names();
    let pair = Env::default().with_segments(2, 1, vec![Rect::new(1., 2., 3., 4.); 2]);
    assert_eq!(
        exact_kernel_style::style::probe_wide(SegmentVar::Right, 1, 0, &pair),
        Some(4.0)
    );
    let mut css = String::new();
    env::css(SegmentVar::Right, 255, 255, 0., &mut css);
    emit(2, &[1, 5, 255, 255, 0], "", &css);
    for id in StyleId::ALL {
        for s in ["1ch", "-0.5Lh"] {
            row(id, s, true)
        }
    }
    for s in [
        "2ch",
        " 1.5lh ",
        "\t+.5Ch\n",
        "1e1LH",
        "ch",
        "2em",
        "",
        "界ch",
        "é",
        "light-dark(#000, #fff)",
        "#ababab",
        "2 ch",
        "0ch",
        ".ch",
        "1.CH",
        "\r\n1LH\x0c",
        "\x0b0ch",
        "1e38ch",
        "-0ch",
        "1e-38ch",
        "0.1lh",
    ] {
        row(StyleId::LineHeight, s, true)
    }
    row(StyleId::Width, "2ch", false);
    for px in [
        0.0,
        4.,
        8.,
        9.,
        10.,
        12.,
        14.,
        16.,
        24.,
        25.,
        -8.,
        -24.,
        134_217_744.,
        -134_217_744.,
        -0.,
        f32::INFINITY,
        f32::NAN,
        f32::from_bits(1),
        f32::MAX,
    ] {
        for c in [8., 16., 0., 3., -8., f32::INFINITY, f32::NAN] {
            let b = cells::border([px; 4]);
            let n = cells::space(px, c);
            let lib = libm::ceil((f64::from(px) / f64::from(c)).abs() - 0.5).max(0.);
            let value = if lib == 0. {
                0.
            } else {
                ((lib * f64::from(c)) as f32).copysign(px)
            };
            assert!(n.to_bits() == value.to_bits() || n.is_nan() && value.is_nan());
            // Encode one representative per NaN class using the input
            // sign used in the committed cells vectors. Preserve -0.
            let answer = |v: f32| {
                if v.is_nan() {
                    f32::NAN.copysign(px).to_bits()
                } else {
                    v.to_bits()
                }
            };
            let mut words = vec![
                px.to_bits(),
                c.to_bits(),
                answer(value),
                b[0].to_bits(),
                b[1].to_bits(),
            ];
            for enabled in [false, true] {
                let env = Env::default().with_cell_spaces(enabled);
                words.push(answer(cells::gap(&env, px, c)));
                if let Dimension::Points(v) = Dimension::Points(px).spaced(&env, c) {
                    words.push(answer(v))
                }
            }
            emit(3, &words, "", "")
        }
    }
    for (cols, rows, len) in [
        (0, 0, 0),
        (0, 1, 0),
        (1, 0, 0),
        (1, 1, 0),
        (1, 1, 1),
        (1, 2, 2),
        (2, 2, 3),
        (3, 2, 6),
        (255, 255, 1),
    ] {
        let segments = (0..len).map(|i| Rect::new(i as f32, 2., 3., 4.)).collect();
        let e = Env::default().with_segments(cols, rows, segments);
        for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1), (2, 1), (3, 2), (255, 255)] {
            emit(
                4,
                &[
                    cols.into(),
                    rows.into(),
                    len,
                    x.into(),
                    y.into(),
                    e.segments_consistent() as u32,
                    e.segment(x, y).map_or(u32::MAX, |v| v.x as u32),
                ],
                "",
                "",
            )
        }
    }
    for r in [
        Rect::new(-0., -0., -0., -0.),
        Rect::new(1., -2., 3., 7.),
        Rect::new(33554432., 2., 1., 4.),
        Rect::new(65536., 65537., -65536., -65537.),
        Rect::new(33554430., 33554432., -33554430., -33554432.),
        Rect::new(f32::INFINITY, 0., 0., 1.),
        Rect::new(0., f32::NEG_INFINITY, 0., 1.),
        Rect::new(0., 0., f32::INFINITY, 1.),
        Rect::new(0., 0., 1., f32::INFINITY),
    ] {
        let e = Env::default().with_segments(2, 1, vec![r, r]);
        for v in SegmentVar::ALL {
            for plus in [-0., 0., -33554432., 1., f32::MAX] {
                let Dimension::Points(result) = Dimension::Segment(v, 1, 0, plus).resolve(&e)
                else {
                    panic!()
                };
                emit(
                    5,
                    &[
                        r.x.to_bits(),
                        r.y.to_bits(),
                        r.width.to_bits(),
                        r.height.to_bits(),
                        r.is_finite() as u32,
                        v as u32,
                        v.of(&r).to_bits(),
                        plus.to_bits(),
                        result.to_bits(),
                    ],
                    "",
                    "",
                )
            }
        }
        for v in env::TitleBarVar::ALL {
            emit(
                6,
                &[
                    r.x.to_bits(),
                    r.y.to_bits(),
                    r.width.to_bits(),
                    r.height.to_bits(),
                    v as u32,
                    v.of(&r).to_bits(),
                ],
                "",
                "",
            )
        }
    }
}

fn names() {
    for s in [
        "",
        "top",
        "right",
        "bottom",
        "left",
        "width",
        "height",
        "titlebar-area-x",
        "titlebar-area-y",
        "titlebar-area-width",
        "titlebar-area-height",
        "-exact-layout-margins-inset-top",
        "-exact-safe-area-corners-inset-bottom",
        "-exact-readable-content-inset-top",
        "-exact-readable-content-corners-inset-right",
        "-exact-layout-margins-corners-inset-left",
        "-exact-safe-area-corners-inset-x",
    ] {
        let tag = |n: Option<u32>| n.unwrap_or(u32::MAX);
        emit(
            7,
            &[
                tag(env::Edge::from_name(s).map(|e| e as u32)),
                tag(env::Region::from_name(s).map(|(r, e)| ((r as u32) << 8) | e as u32)),
                tag(SegmentVar::from_name(s).map(|v| v as u32)),
                tag(env::TitleBarVar::from_name(s).map(|t| t as u32)),
            ],
            s,
            "",
        );
    }
    for kind in 0..=255u8 {
        for (x, y) in [(0, 0), (15, 15), (16, 15), (15, 16)] {
            let v = match exact_kernel_style::style::probe_decode(kind, 1., x, y) {
                Some(Dimension::Segment(v, a, b, 1.)) if (a, b) == (x, y) => v as u32,
                None => u32::MAX,
                other => panic!("{other:?}"),
            };
            emit(
                8,
                &[env::linked() as u32, kind.into(), x.into(), y.into(), v],
                "",
                "",
            )
        }
    }
    for v in SegmentVar::ALL {
        let name = format!("viewport-segment-{}", v.name());
        for (x, y) in [("1", "+0"), ("1", "-1"), ("1", "16")] {
            let n = match exact_kernel_style::style::probe_named(&name, &[x, y]) {
                Ok(Dimension::Segment(v, x, y, _)) => {
                    0x07000000 | ((v as u32) << 16) | ((y as u32) << 8) | x as u32
                }
                Err(e) => e as u32 + 1,
                other => panic!("{other:?}"),
            };
            emit(9, &[env::linked() as u32, n], &name, y)
        }
    }
}

fn spaces() {
    let dims = [
        Dimension::Calc(0., 14.),
        Dimension::Calc(-0., 14.),
        Dimension::Calc(10., 8.),
        Dimension::Percent(10.),
        Dimension::Auto,
        Dimension::Points(8.0),
        Dimension::parse_calc("calc(0% + 14px + 0vw)").unwrap(),
        Dimension::parse_calc("calc(50% + 8px + 0vw)").unwrap(),
        Dimension::parse_calc("min(12%, 32px)").unwrap(),
    ];
    for enabled in [true, false] {
        let env = Env::default().with_cell_spaces(enabled);
        for d in &dims {
            let (tag, a, b, mask) = match d.resolve(&env) {
                Dimension::Points(v) => (2, v, 0., 0),
                Dimension::Calc(p, v) => (4, p, v, 0),
                Dimension::Compare(c) => {
                    let a = c.value(&env, Some(0.));
                    let b = c.value(&env, Some(1e4));
                    (
                        9,
                        a.unwrap_or_default(),
                        b.unwrap_or_default(),
                        u32::from(a.is_some()) + 2 * u32::from(b.is_some()),
                    )
                }
                _ => (0, 0., 0., 0),
            };
            for cell in [8f32, 16f32] {
                let got = d.spaced(&env, cell);
                let (op, bits) = match got {
                    Dimension::Points(n) if enabled => (1, n.to_bits()),
                    other => {
                        assert_eq!(d, &other);
                        (0, 0)
                    }
                };
                emit(
                    10,
                    &[
                        enabled as u32,
                        cell.to_bits(),
                        tag,
                        a.to_bits(),
                        b.to_bits(),
                        mask,
                        op,
                        bits,
                    ],
                    "",
                    "",
                )
            }
        }
    }
}

fn comparison_spaces() {
    use exact_kernel_style::wire::codec::Writer;
    fn tag(d: &Dimension) -> (u32, u32, u32) {
        match d {
            Dimension::Points(v) => (2, v.to_bits(), 0),
            Dimension::Calc(p, x) => (4, p.to_bits(), x.to_bits()),
            Dimension::Percent(v) => (3, v.to_bits(), 0),
            Dimension::Auto => (0, 0, 0),
            Dimension::Intrinsic(_) => (1, 0, 0),
            Dimension::Env(..) => (5, 0, 0),
            Dimension::Region(..) => (6, 0, 0),
            Dimension::Segment(..) => (7, 0, 0),
            Dimension::Viewport(..) => (8, 0, 0),
            Dimension::Compare(_) => (9, 0, 0),
        }
    }
    let mut dims = vec![
        Dimension::Calc(0., 14.),
        Dimension::Calc(-0., -14.),
        Dimension::Calc(50., 8.),
        Dimension::Percent(12.),
        Dimension::Points(15.),
        Dimension::Auto,
        Dimension::Env(exact_kernel_style::Edge::Top, 13.),
    ];
    for expr in [
        "min(12%, 32px)",
        "max(0%, 14px)",
        "max(0%, -14px)",
        "max(2vw, 0%)",
        "min(1%, 4vw)",
        "calc(0% + 14px + 0vw)",
        "calc(50% + 8px + 0vw)",
        "clamp(14px, 20%, 14px)",
        "min(0.001%, 10px)",
        "max(2vh, 0%)",
        "min(0%, -15px)",
        "min(1%, 50000000px)",
    ] {
        dims.push(Dimension::parse_calc(expr).unwrap_or_else(|| panic!("{expr}")));
    }
    for enabled in [false, true] {
        let mut env = Env::default().with_cell_spaces(enabled);
        env.viewport_width = 320.;
        env.viewport_height = 640.;
        env.root_font_size = 18.;
        for d in &dims {
            let resolved = d.resolve(&env);
            let mut w = Writer::new();
            if let Dimension::Compare(c) = &resolved {
                c.encode(&mut w)
            }
            let (t, a, b) = tag(&resolved);
            for cell in [8f32, 16f32] {
                let expected = d.spaced(&env, cell);
                let (op, bits) = match expected {
                    Dimension::Points(v) if enabled => (0, v.to_bits()),
                    _ => {
                        assert_eq!(&expected, d);
                        (1, 0)
                    }
                };
                emit_bytes(
                    11,
                    &[enabled as u32, cell.to_bits(), tag(d).0, t, a, b, op, bits],
                    w.as_slice(),
                    "",
                );
            }
        }
    }
}

fn snapshots() {
    use exact_kernel_style::{AxisOffer, ButtonFonts, ControlFont, ControlTextStyles, Offer};
    let font = |size| ControlFont {
        family: "Test".into(),
        family_id: 3,
        size,
        weight: 400,
        style: Default::default(),
    };
    for i in 0..55u32 {
        for v in [0., -0., f32::INFINITY, f32::NEG_INFINITY, f32::NAN, -1., 1.] {
            let at = |j| if i == j { v } else { j as f32 + 1. };
            let quad = |j: u32| std::array::from_fn(|k| at(j + k as u32));
            let rect = |j| {
                let [a, b, c, d] = quad(j);
                Rect::new(a, b, c, d)
            };
            let mut e = Env::new(at(51), at(52), at(53), at(54))
                .with_segments(2, 1, vec![rect(43), rect(47)])
                .with_screen(Some((at(20), at(21))))
                .with_regions(Some(std::array::from_fn(|j| quad(j as u32 * 4))))
                .with_titlebar_area(Some(rect(22)));
            e.root_local = Some(quad(26));
            e.local = Some(quad(30));
            e.border_scale = Some(at(34));
            e.control_text_styles = Some(ControlTextStyles {
                field: font(at(35)),
                textarea: font(at(36)),
                button: font(at(37)),
            });
            e.button_fonts = Some(ButtonFonts {
                mini: Some(font(at(38))),
                small: Some(font(at(39))),
                medium: Some(font(at(40))),
                large: Some(font(at(41))),
            });
            emit(13, &[i, v.to_bits(), e.is_finite() as u32], "", "");
        }
    }
    let base = Env::new(1., 2., 3., 4.);
    for mask in 0..16u32 {
        let mut e =
            base.with_regions((mask & 1 != 0).then(|| {
                std::array::from_fn(|j| std::array::from_fn(|i| (10 + j * 4 + i) as f32))
            }))
            .with_titlebar_area((mask & 2 != 0).then(|| Rect::new(30., 31., 32., 33.)));
        if mask & 4 != 0 {
            e.local = Some([34., 35., 36., 37.])
        }
        if mask & 8 != 0 {
            e.root_local = Some([38., 39., 40., 41.])
        }
        for edge in env::Edge::ALL {
            for r in env::Region::ALL {
                let v = env::TitleBarVar::ALL[edge as usize];
                emit(
                    14,
                    &[
                        mask,
                        edge as u32,
                        r as u32,
                        e.inset(edge).to_bits(),
                        e.root_inset(edge).to_bits(),
                        e.local.map_or(u32::MAX, |_| e.local_inset(edge).to_bits()),
                        e.region_inset(r, edge).to_bits(),
                        e.titlebar(v).map_or(u32::MAX, f32::to_bits),
                    ],
                    "",
                    "",
                );
            }
        }
    }
    for mask in 0..4 {
        for w in [0., -0., 1., -1., f32::NAN, f32::INFINITY] {
            for h in [0., -0., 2., -1., f32::NAN, f32::INFINITY] {
                let axis = |ok, v| {
                    if ok {
                        AxisOffer::Definite(v)
                    } else {
                        AxisOffer::MinContent
                    }
                };
                let old = base.with_viewport(Offer::definite(7., 8.));
                let e = old.with_viewport(Offer {
                    width: axis(mask & 1 != 0, w),
                    height: axis(mask & 2 != 0, h),
                });
                emit(
                    15,
                    &[
                        mask,
                        w.to_bits(),
                        h.to_bits(),
                        e.viewport_width.to_bits(),
                        e.viewport_height.to_bits(),
                    ],
                    "",
                    "",
                );
            }
        }
    }
    for on in [false, true] {
        let e = base
            .with_cell_spaces(on)
            .with_cell_borders(!on)
            .with_insets(9., 10., 11., 12.)
            .with_screen(Some((5., 6.)))
            .with_segments(1, 2, vec![Rect::new(3., 4., 5., 6.); 2]);
        emit(
            16,
            &[
                on as u32,
                e.cell_borders.into(),
                e.cell_spaces.into(),
                e.top.to_bits(),
                e.left.to_bits(),
                e.root_font_size.to_bits(),
                e.screen.unwrap().1.to_bits(),
                e.segments[1].height.to_bits(),
                e.cols.into(),
                e.rows.into(),
            ],
            "",
            "",
        );
    }
}

fn labels() {
    use env::{Edge, EnvRefusal::*, Region, TitleBarVar};
    for i in [0, 1, 2, 3, 4, 5, 6, 7, 255] {
        for (group, word) in [
            Edge::from_index(i).map(|v| v.name()),
            Region::from_index(i).map(|v| v.prefix()),
            SegmentVar::from_index(i).map(|v| v.name()),
            TitleBarVar::from_index(i).map(|v| v.name()),
        ]
        .into_iter()
        .enumerate()
        {
            emit(
                17,
                &[group as u32, i.into(), word.map_or(u32::MAX, |_| i.into())],
                "",
                word.unwrap_or_default(),
            );
        }
    }
    for refusal in [IndexCount, IndexForm, IndexRange, UnknownVariable, Unlinked] {
        emit(17, &[4, refusal as u32], "", refusal.reason())
    }
    for (i, (a, b)) in env::ENV_NAMES.into_iter().enumerate() {
        emit(17, &[5, i as u32], "", a);
        emit(17, &[6, i as u32], "", b);
    }
    for (i, s) in [env::LOCAL_PREFIX, env::KEYBOARD_BOTTOM, TitleBarVar::PREFIX]
        .into_iter()
        .enumerate()
    {
        emit(17, &[7 + i as u32, 0], "", s)
    }
    emit(17, &[10, SegmentVar::MAX_INDEX.into()], "", "");
}

fn local_probe() {
    use env::Edge;
    if let Ok(key) = std::env::var("KS_ENV_PROBE") {
        std::panic::set_hook(Box::new(|info| {
            println!("{}", info.payload_as_str().unwrap_or(""));
            std::process::exit(11)
        }));
        if key == "enabled" {
            env::enable_strict_local_insets()
        }
        let e = Env::new(1., 2., 3., 4.);
        for edge in Edge::ALL {
            println!("{}", e.local_inset(edge).to_bits())
        }
        std::process::exit(0)
    }
    for (kind, key) in ["fallback", "enabled", "strict"].into_iter().enumerate() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .env("KS_ENV_PROBE", key)
            .env(
                "EXACT_STRICT_LOCAL_INSETS",
                if key == "strict" { "1" } else { "0" },
            )
            .output()
            .unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        emit(
            18,
            &[kind as u32, output.status.code().unwrap_or(-1) as u32],
            "",
            text.trim_end(),
        );
    }
}

fn browser_cases() {
    use exact_kernel_style::style::probe_browser;
    for r in env::Region::ALL {
        for edge in env::Edge::ALL {
            let name = format!("{}{}", r.prefix(), edge.name());
            for s in [
                format!("env({name})"),
                format!("calc( env({name}, [{{{name}}}]) + 3px)"),
                format!(
                    "var(-{name},\\2d exact-{}{})",
                    &r.prefix()[7..],
                    edge.name()
                ),
                format!("x{name} {name}x 名{name} {name}ü {name}() {name}"),
                format!("/*{name}*/ '{name}' \"{name}\" #{} @{} {name}", name, name),
                format!("url({name}) Url( '{name}' ) url(a\\){name}) {name}"),
                format!("-.5e+4{name} 10{name} +.2{name} 2.{name} +{name}"),
                format!("<!--{name}-->{name} --> {name}"),
                format!("{name} [ ( {{ {name}"),
                format!("/* {name} *"),
                format!(
                    "#1{name} @{name} :{name} -\\65 xact-{}{}",
                    &r.prefix()[7..],
                    edge.name()
                ),
            ] {
                emit(19, &[], &s, &probe_browser(&s));
            }
        }
    }
    for s in [
        "",
        "calc(2% + 3px)",
        "(",
        "[-exact-",
        "\\",
        "\\x{",
        "-exact-",
        "-exact-[] {} (( ))",
        "env(-exact-layout-margins-inset-\\6c eft)",
        "env(\\00002D\r\nexact-layout-margins-inset-left)",
        "calc(var(--exact-layout-margins-inset-bottom) + 2rem)",
        "/*-exact-*/",
        "-exact-\0",
        "-exact-\\\n",
        "-exact- \"x\\\r\ny\"",
        "url(-exact-",
        "\\000075rl(-exact-layout-margins-inset-top)",
        "-exact- \"foo\n-exact-layout-margins-inset-top",
        "1e-exact-layout-margins-inset-top",
        "-exact- 1 1. 1.2e 1e-1 .3E-2",
        "-exact- /*-*/x",
    ] {
        emit(19, &[], s, &probe_browser(s));
    }
}

fn readers() {
    use exact_kernel_style::{Edge, GridTrack, GridTracks, StyleProps, ViewportUnit};
    let compare = |s| match Dimension::parse_calc(s).unwrap() {
        Dimension::Compare(c) => c,
        d => panic!("{s}: {d:?}"),
    };
    let rem = compare("min(2rem, 3%)");
    let plain = compare("min(4px, 2%)");
    let mut s = StyleProps::default();
    s.rare.grid_template_columns = GridTracks::from_tracks(vec![GridTrack::Calc(rem.clone())]);
    s.rare.grid_template_rows = GridTracks::from_tracks(vec![GridTrack::Calc(plain.clone())]);
    for (tag, d) in [
        (0, Dimension::Auto),
        (2, Dimension::Points(3.)),
        (3, Dimension::Percent(10.)),
        (4, Dimension::Calc(20., 4.)),
        (5, Dimension::Env(Edge::Left, 0.)),
        (
            6,
            Dimension::Region(env::Region::LayoutMargins, Edge::Bottom, 1.),
        ),
        (7, Dimension::Segment(SegmentVar::Right, 0, 1, 1.)),
        (8, Dimension::Viewport(ViewportUnit::Vh, 4.)),
        (9, Dimension::Compare(plain.clone())),
        (10, Dimension::Compare(rem.clone())),
    ] {
        s.width = d;
        for mask in 0..8u32 {
            s.mask = Default::default();
            for (i, id) in [
                StyleId::Width,
                StyleId::GridTemplateColumns,
                StyleId::GridTemplateRows,
            ]
            .into_iter()
            .enumerate()
            {
                if mask & (1 << i) != 0 {
                    s.mask.set(id)
                }
            }
            let flags = env::root_font_readers(&s);
            emit(
                20,
                &[
                    tag,
                    mask,
                    env::uses_env(&s) as u32,
                    flags.words[0] as u32,
                    (flags.words[0] >> 32) as u32,
                ],
                "",
                "",
            );
        }
    }
}
fn copied_fonts() {
    use exact_kernel_style::{ButtonFonts, ControlFont, ControlTextStyles, FontStyle};
    let font = |i: u16| ControlFont {
        family: format!("字{i}"),
        family_id: 65535 - i,
        size: i as f32,
        weight: 601 + i,
        style: FontStyle::Italic,
    };
    for mask in 0..16u32 {
        let mut e = Env::default();
        e.control_text_styles = Some(ControlTextStyles {
            field: font(1),
            textarea: font(2),
            button: font(3),
        });
        e.button_fonts = Some(ButtonFonts {
            mini: (mask & 1 != 0).then(|| font(4)),
            small: (mask & 2 != 0).then(|| font(5)),
            medium: (mask & 4 != 0).then(|| font(6)),
            large: (mask & 8 != 0).then(|| font(7)),
        });
        let f = e.clone().with_cell_spaces(true);
        assert_eq!(e.control_text_styles, f.control_text_styles);
        assert_eq!(e.button_fonts, f.button_fonts);
        let c = f.control_text_styles.as_ref().unwrap();
        let b = f.button_fonts.as_ref().unwrap();
        for (i, font) in [
            Some(&c.field),
            Some(&c.textarea),
            Some(&c.button),
            b.mini.as_ref(),
            b.small.as_ref(),
            b.medium.as_ref(),
            b.large.as_ref(),
        ]
        .into_iter()
        .enumerate()
        {
            let mut args = vec![mask, i as u32, font.is_some() as u32];
            if let Some(v) = font {
                args.extend([
                    v.family_id as u32,
                    v.weight as u32,
                    v.style as u32,
                    v.size.to_bits(),
                ])
            }
            emit(21, &args, "", font.map_or("", |v| v.family.as_str()));
        }
    }
}
fn measures(link: bool) {
    {
        let e = Env::new(1., 2., 3., 4.)
            .with_segments(2, 1, vec![Rect::new(5., 6., 7., 8.); 2])
            .with_regions(Some([[1., 4., 9., 16.]; 5]));
        for (tag, kind, edge, x, y) in [
            (5, 0, 3, 0, 0),
            (6, 2, 2, 0, 0),
            (7, 4, 0, 1, 0),
            (7, 5, 0, 1, 0),
            (7, 0, 0, 2, 0),
            (7, 0, 0, 0, 1),
        ] {
            let d = match tag {
                5 => Dimension::Env(env::Edge::Left, 2.),
                6 => Dimension::Region(env::Region::LayoutMarginsCorners, env::Edge::Bottom, 2.),
                _ => Dimension::Segment(SegmentVar::ALL[kind as usize], x, y, 2.),
            };
            let answer = match d.resolve(&e) {
                Dimension::Points(v) => v.to_bits(),
                Dimension::Auto => u32::MAX,
                _ => unreachable!(),
            };
            emit(
                22,
                &[tag, kind, edge, x.into(), y.into(), link as u32, answer],
                "",
                "",
            );
        }
    }
}

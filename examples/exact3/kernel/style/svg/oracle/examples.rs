include!("svg_reference.inc");
include!("published.inc");
fn emit(kind: u32, s: &str, t: &str, r: &[u8], w: &[u32]) {
    print!("svg ");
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
fn scalar(s: &str) {
    let d = Length::parse(s);
    let x = d.map_or(0, |d| dim(&d.dimension()));
    emit(
        0,
        s,
        "",
        &[],
        &[
            x as u32,
            (x >> 32) as u32,
            attribute(false).accepts(s) as u32,
            attribute(true).accepts(s) as u32,
            d.map_or(0, |v| v.resolve(73.).to_bits()),
        ],
    );
    if let Some(o) = TransformOrigin::parse(s) {
        let (x, y) = (dim(&o.x), dim(&o.y));
        let (u, v) = o.resolve(31., 73.);
        emit(
            1,
            s,
            &o.css(),
            &[],
            &[
                x as u32,
                (x >> 32) as u32,
                y as u32,
                (y >> 32) as u32,
                u.to_bits(),
                v.to_bits(),
            ],
        );
    } else {
        emit(1, s, "", &[], &[])
    }
    if let Some(o) = PaintOrder::parse(s) {
        let [a, b, c] = o.0;
        emit(2, s, &o.css(), &[], &[u32::from_le_bytes([a, b, c, 0])])
    } else {
        emit(2, s, "", &[], &[u32::MAX])
    }
    if let Some(a) = DashArray::parse(s) {
        let mut data = vec![a.0.len() as u32];
        data.extend(a.0.iter().map(|x| x.to_bits()));
        data.extend(a.pattern(-1.25).into_iter().map(f32::to_bits));
        emit(3, s, &a.css(), &[], &data)
    } else {
        emit(3, s, "", &[], &[])
    }
}
fn paint(s: &str) {
    if let Some(p) = Paint::parse(s) {
        let (tag, id, color) = match &p {
            Paint::None => (1, "", None),
            Paint::CurrentColor => (2, "", None),
            Paint::Color(c) => (3, "", Some(*c)),
            Paint::Url(id, fallback) => match fallback {
                PaintFallback::Default => (4, &**id, None),
                PaintFallback::None => (5, &**id, None),
                PaintFallback::CurrentColor => (6, &**id, None),
                PaintFallback::Color(c) => (7, &**id, Some(*c)),
            },
        };
        let mut bytes = id.as_bytes().to_vec();
        let n = bytes.len() as u32;
        let code = color.map(Paint::Color);
        for wire in [false, true] {
            bytes.truncate(n as usize);
            if let Some(c) = &code {
                bytes.extend(if wire { c.wire() } else { c.css() }.bytes())
            }
            let text = if wire { p.wire() } else { p.css() };
            emit(4, s, &text, &bytes, &[tag, n])
        }
    } else if matches!(s, "url(#)" | "url()" | "url(#a" | "") {
        emit(4, s, "", &[], &[0, 0])
    }
    if let Some(m) = MarkerRef::parse(s) {
        let id = m.url().unwrap_or("");
        emit(
            5,
            s,
            &m.css(),
            id.as_bytes(),
            &[if id.is_empty() { 1 } else { 4 }, id.len() as u32],
        )
    } else {
        emit(5, s, "", &[], &[0, 0])
    }
}
fn filter(s: &str) {
    use filter::FilterFn::*;
    let Some(list) = ks_filter(s) else {
        emit(6, s, "", &[], &[]);
        return;
    };
    let mut words = vec![list.0.len() as u32];
    let mut bytes = Vec::new();
    for f in &list.0 {
        let mut index = [0; 5];
        let single = |k, v: f32| [k, v.to_bits(), 0, 0, 0];
        match f {
            Url(id) => {
                index[0] = 1;
                index[4] = id.len() as u32;
                bytes.extend(id.bytes())
            }
            Blur(v) => index = single(2, *v),
            Brightness(v) => index = single(3, *v),
            Contrast(v) => index = single(4, *v),
            DropShadow(a, b, c, d) => {
                index = [5, a.to_bits(), b.to_bits(), c.to_bits(), d.is_some() as u32]
            }
            Grayscale(v) => index = single(6, *v),
            HueRotate(v) => index = single(7, *v),
            Invert(v) => index = single(8, *v),
            Opacity(v) => index = single(9, *v),
            Saturate(v) => index = single(10, *v),
            Sepia(v) => index = single(11, *v),
        }
        words.extend(index)
    }
    emit(6, s, &list.wire(), &bytes, &words)
}
fn commands(s: &str) {
    let v = view(s).map(|v| [v.x, v.y, v.width, v.height].map(f32::to_bits));
    emit(7, s, "", &[], v.as_ref().map_or(&[][..], |a| &a[..]));
    let mut w = Vec::new();
    if let Some(path) = parse_d_motion(s) {
        for c in path.0 {
            w.push(c.verb as u32);
            w.extend(c.args.map(|x| (x as f32).to_bits()))
        }
    }
    emit(8, s, "", &[], &w);
    let (prefix, ends) = path::parse_d_commands(s);
    assert_eq!(parse_d(s), prefix);
    let mut data = vec![parse_d_whole(s).is_some() as u32, ends.len() as u32];
    data.extend(ends.into_iter().map(|i| i as u32));
    data.extend(shape_words(Some(prefix)));
    emit(11, s, "", &[], &data);
    let pts = parse_points(s)
        .into_iter()
        .flat_map(|(x, y)| [x.to_bits(), y.to_bits()])
        .collect::<Vec<_>>();
    emit(12, s, "", &[], &pts);
    let authored = path::parse_d_authored(s).map(|v| {
        v.into_iter()
            .map(|c| (c.verb, c.args.map(f64::to_bits)))
            .collect::<Vec<_>>()
    });
    assert_eq!(
        authored,
        parse_d_motion(s).map(|p| p
            .0
            .into_iter()
            .map(|c| (c.verb, c.args.map(f64::to_bits)))
            .collect::<Vec<_>>())
    );
}
fn main() {
    let o = TransformOrigin {
        x: D::Calc(50., 5.),
        y: D::Points(12.),
    };
    let (x, y) = o.resolve(80., 50.);
    emit(13, "", &o.css(), &[], &[x.to_bits(), y.to_bits()]);
    for s in include_str!("svg_cases.inc").lines().chain([
        "",
        " ",
        "\t",
        "\u{a0}2px\u{3000}",
        "\x0b4\x0b",
        "\n4,\r\n 5",
        "url(#x\0y)",
        "\0",
        "#fff",
        "0%",
        "center center",
        "top top",
        "right right",
        "2% bottom -1px",
        "bottom 3%",
        "left left",
        "top 0 0",
        "2% 4% 0 0",
        "5 6 7 8",
        "url( #a )",
        "url( ''#'' )",
    ]) {
        scalar(s);
        paint(s);
        filter(s);
        commands(s);
    }
    for n in [63, 64, 65] {
        scalar(&"1 ".repeat(n));
    }
    let env = Env::default();
    for (w, h) in [
        (100., 50.),
        (33., 45.),
        (1.5, 0.01),
        (2., 3.),
        (0., 0.),
        (1., -2.),
        (-2., 8.),
        (f32::MAX, 2.),
        (f32::INFINITY, 1.),
        (f32::from_bits(1), 1.),
    ] {
        let d = Viewport {
            width: w,
            height: h,
            env: &env,
        }
        .diagonal();
        emit(9, "", "", &[], &[w.to_bits(), h.to_bits(), d.to_bits()]);
        for (u, v) in [
            (None, None),
            (Some(1.), None),
            (None, Some(2.)),
            (Some(0.), Some(2.)),
            (Some(3.), Some(4.)),
            (Some(20.), Some(40.)),
            (Some(-1.), Some(2.)),
            (Some(f32::NAN), Some(2.)),
            (Some(3.), Some(f32::NAN)),
            (Some(0.001), Some(0.02)),
        ] {
            for kind in 0..3 {
                let (x, y) = (1.25f32, -2.5f32);
                let a = if kind == 2 { Some(u.unwrap_or(0.)) } else { u };
                let b = if kind == 2 { a } else { v };
                let path = match kind {
                    0 => ellipse(x, y, a, b),
                    1 => ks_rectangle(x, y, w, h, a, b),
                    _ => circle(x, y, a.unwrap()),
                };
                let mut words = vec![
                    (kind == 1) as u32,
                    x.to_bits(),
                    y.to_bits(),
                    w.to_bits(),
                    h.to_bits(),
                    a.unwrap_or(0.).to_bits(),
                    b.unwrap_or(0.).to_bits(),
                    a.is_some() as u32 + 2 * b.is_some() as u32,
                ];
                words.extend(shape_words(path));
                emit(10, "", "", &[], &words)
            }
        }
    }
    viewport_cases();
    origin_values();
    filter_values();
    paint_values();
    geometry_values();
    provider_values();
    published();
    // Public constructors allow all u8 indices, including positions
    // above the authored 16-column limit.
    {
        use exact_kernel_style::style::env::{Rect, SegmentVar};
        let cells=(0..255).map(|x|Rect::new(x as f32,0.,4.,5.)).collect();
        let grid=Env::new(0.,0.,0.,0.).with_segments(255,1,cells);
        let vp=Viewport{width:7.,height:8.,env:&grid};
        for x in [0u8,15,16,254,255] {
            let got=vp.resolve(D::Segment(SegmentVar::Right,x,0,1.),13.);
            assert_eq!(got,(x<255).then_some(x as f32+5.));
        }
    }
    let mut width=exact_kernel_style::StyleProps::default();
    let set=|style:&mut exact_kernel_style::StyleProps, s:&str| style.set_dynamic(exact_kernel_style::StyleId::Width,&exact_kernel_style::StyleValue::Text(s.into()));
    assert!(set(&mut width,"-1px").is_err());
    set(&mut width,"calc(-1px)").unwrap();
    assert_eq!(width.width,D::Points(0.));
    assert_eq!(exact_kernel_style::style::calc::narrow(23.25),23.25);
    // A Comparison backed by authored text needs the calc owner's
    // substitution service before it has a numeric tree.
    let env=Env::new(4.,3.,2.,1.);
    let vp=Viewport{width:93.,height:38.,env:&env};
    for (text,expected) in [("env(safe-area-inset-top, 19px)",4.),("env(viewport-segment-width 2 0, 25%)",23.25),("calc(var(--exact-keyboard-inset-bottom) + 10px)",10.)] {
        let mut style=exact_kernel_style::StyleProps::default();
        style.set_dynamic(exact_kernel_style::StyleId::Rx,&exact_kernel_style::StyleValue::Text(text.into())).unwrap();
        assert!(matches!(&style.rx,D::Compare(c) if c.node().is_none()));
        let mut again=exact_kernel_style::StyleProps::default();
        again.set_dynamic(exact_kernel_style::StyleId::Rx,&exact_kernel_style::StyleValue::Text(text.into())).unwrap();
        let (D::Compare(a),D::Compare(b))=(&style.rx,&again.rx) else {unreachable!()};
        assert_eq!(a.identity(),b.identity());
        if text.starts_with("calc") { assert!(a.owner_expression().is_some()); }
        assert_eq!(vp.x(style.rx.clone()),expected);
        style.ry=D::Points(3.);
        let ellipse=exact_kernel_style::svg::shape::geometry(exact_kernel_style::NodeType::SvgEllipse,&Default::default(),&style,vp).unwrap();
        assert!(matches!(ellipse.0[0],exact_kernel_style::svg::path::Seg::Move(x,_) if x==expected));
    }
}

fn viewport_cases() {
    for id in PropId::ALL {
        let (kind, keys) = match AttributeLength::of(id) {
            None => (0, String::new()),
            Some(a) => (
                if a.list {
                    2
                } else if a.keywords.is_empty() {
                    1
                } else if a.keywords[0] == "left" {
                    3
                } else {
                    5
                },
                a.keywords.join(" "),
            ),
        };
        emit(14, &keys, "", &[], &[id as u32, kind])
    }
    for text in [
        None,
        Some(""),
        Some("-3.5px"),
        Some("1cm"),
        Some("105%"),
        Some("NaN"),
        Some("1qu"),
    ] {
        emit(
            15,
            text.unwrap_or_default(),
            "",
            &[],
            &[text.is_some() as u32, length::prop(text, 53.).to_bits()],
        )
    }
    for (name, factor) in Length::ABSOLUTE_UNITS {
        emit(
            16,
            name,
            length::ATTRIBUTE_LENGTH_DIAGNOSTIC,
            &[],
            &[factor.to_bits(), Length::ZERO.resolve(100.).to_bits()],
        )
    }
    let env = Env::default();
    for (tag, a, b, d) in [
        (0, 0., 0., D::Auto),
        (
            1,
            0.,
            0.,
            D::Intrinsic(exact_kernel_style::style::IntrinsicSize::MinContent),
        ),
        (2, -1.25, 0., D::Points(-1.25)),
        (2, -0., 0., D::Points(-0.)),
        (3, 15., 0., D::Percent(15.)),
        (4, -17., 13.5, D::Calc(-17., 13.5)),
        (
            8,
            0.,
            0.,
            D::Viewport(exact_kernel_style::style::ViewportUnit::ALL[0], 50.),
        ),
    ] {
        for (w, h) in [(40., 30.), (0., 1.5), (-124., 34.), (1e20, 0.25)] {
            let vp = Viewport {
                env: &env,
                width: w,
                height: h,
            };
            let r = vp.resolve(d.clone(), 71.);
            let resolved = d.resolve(&env);
            let (t, v) = match resolved {
                D::Auto => (0, 0.),
                D::Points(v) => (2, v),
                _ => (tag, a),
            };
            emit(
                17,
                "",
                "",
                &[],
                &[
                    tag,
                    (a as f32).to_bits(),
                    (b as f32).to_bits(),
                    w.to_bits(),
                    h.to_bits(),
                    t,
                    v.to_bits(),
                    vp.x(d.clone()).to_bits(),
                    vp.y(d.clone()).to_bits(),
                    vp.d(d.clone()).to_bits(),
                    vp.coord(Some(d.clone()), 0.25, 71.).to_bits(),
                    r.is_some() as u32,
                    r.unwrap_or_default().to_bits(),
                    vp.coord(None, 0.25, 71.).to_bits(),
                ],
            )
        }
    }
}
fn origin_values() {
    let center = D::Percent(50.);
    let css = TransformOrigin::default();
    let svg = TransformOrigin::SVG;
    for o in [
        css,
        svg,
        TransformOrigin {
            x: center.clone(),
            y: D::Points(50.),
        },
        TransformOrigin {
            x: D::Points(50.),
            y: center,
        },
        TransformOrigin {
            x: D::Calc(-25., 2.),
            y: D::Calc(40., -8.),
        },
        TransformOrigin {
            x: D::Points(-0.),
            y: D::Auto,
        },
        TransformOrigin {
            x: D::Points(f32::INFINITY),
            y: D::Percent(1.),
        },
        TransformOrigin {
            x: D::Auto,
            y: D::Calc(2., f32::NEG_INFINITY),
        },
        TransformOrigin {
            x: D::Viewport(
                exact_kernel_style::style::ViewportUnit::ALL[0],
                f32::INFINITY,
            ),
            y: D::Auto,
        },
    ] {
        let mut words = vec![];
        for d in [&o.x, &o.y] {
            let (tag, x, y) = match *d {
                D::Auto => (0, 0., 0.),
                D::Points(v) => (2, v, 0.),
                D::Percent(v) => (3, v, 0.),
                D::Calc(p, v) => (4, p, v),
                D::Viewport(_, v) => (8, v, 0.),
                _ => unreachable!(),
            };
            words.extend([tag, x.to_bits(), y.to_bits()]);
        }
        let (x, y) = o.resolve(30., 75.);
        let (p, q) = o.point((4., -7., 30., 75.));
        words.extend([
            o.centred() as u32,
            o.is_finite() as u32,
            x.to_bits(),
            y.to_bits(),
            p.to_bits(),
            q.to_bits(),
        ]);
        emit(18, "", "", &[], &words);
    }
}
fn filter_values() {
    use filter::{FilterFn::*, FilterList};
    let controls: String = (0..=127u8).map(char::from).collect();
    for list in [
        FilterList::default(),
        FilterList(vec![Url(controls.into()), Url("深()\"'\\\x7f".into())]),
        FilterList(vec![
            Blur(-0.),
            Brightness(0.5),
            Contrast(2.),
            Grayscale(0.25),
            HueRotate(-12.),
            Invert(1.),
            Opacity(0.),
            Saturate(7.),
            Sepia(0.125),
        ]),
        FilterList(vec![
            DropShadow(1., -2., 3., None),
            DropShadow(
                0.,
                2.,
                4.,
                Some(exact_kernel_style::ColorValue::Fixed(
                    exact_kernel_style::Color(0x12345678),
                )),
            ),
        ]),
        FilterList(vec![Blur(f32::INFINITY), Opacity(f32::NAN)]),
        FilterList::parse("url('#soft shade')").unwrap(),
    ] {
        for wire in [false, true] {
            let mut words = vec![wire as u32, list.is_finite() as u32, list.is_none() as u32];
            let mut text = String::new();
            for f in &list.0 {
                let start = text.len() as u32;
                let scalar = |k, x: f32| [k, x.to_bits(), 0, 0];
                words.extend(match *f {
                    Url(ref id) => {
                        text.push_str(id);
                        scalar(1, 0.)
                    }
                    Blur(x) => scalar(2, x),
                    Brightness(x) => scalar(3, x),
                    Contrast(x) => scalar(4, x),
                    DropShadow(x, y, b, c) => {
                        if let Some(c) = c {
                            let p = Paint::Color(c);
                            text.push_str(&if wire { p.wire() } else { p.css() });
                        }
                        [5, x.to_bits(), y.to_bits(), b.to_bits()]
                    }
                    Grayscale(x) => scalar(6, x),
                    HueRotate(x) => scalar(7, x),
                    Invert(x) => scalar(8, x),
                    Opacity(x) => scalar(9, x),
                    Saturate(x) => scalar(10, x),
                    Sepia(x) => scalar(11, x),
                });
                words.extend([start, text.len() as u32]);
            }
            emit(
                19,
                &text,
                &if wire { list.wire() } else { list.css() },
                &[],
                &words,
            );
        }
    }
}
fn paint_values() {
    use exact_kernel_style::{Color, ColorValue};
    let current = ColorValue::LightDark(Color(9), Color(10));
    for (i, p) in [
        Paint::default(),
        Paint::CurrentColor,
        Paint::BLACK,
        Paint::Url("p".into(), PaintFallback::default()),
        Paint::Url("p".into(), PaintFallback::None),
        Paint::Url("p".into(), PaintFallback::CurrentColor),
        Paint::Url(
            "p".into(),
            PaintFallback::Color(ColorValue::Fixed(Color(1))),
        ),
        Paint::WHITE,
        Paint::Color(ColorValue::Fixed(Color(0))),
    ]
    .into_iter()
    .enumerate()
    {
        let kind = if i < 7 { i as u32 + 1 } else { 3 };
        let f = p.fallback();
        let fallback = match f {
            None => 0,
            Some(Paint::None) => 1,
            Some(Paint::CurrentColor) => 2,
            Some(Paint::Color(_)) => 3,
            _ => unreachable!(),
        };
        let color = p.resolve(current, false);
        let dark = p.resolve(current, true);
        let receiver = if color.is_none() {
            0
        } else if color != dark {
            1
        } else {
            2
        };
        emit(
            20,
            "",
            &f.map(|v| v.css()).unwrap_or_default(),
            &[],
            &[
                kind,
                fallback,
                receiver,
                color.map_or(0, |x| x.0),
                dark.map_or(0, |x| x.0),
            ],
        );
    }
    for id in [None, Some(""), Some("abc"), Some("深")] {
        let m = MarkerRef(id.map(Into::into));
        let got = m.url();
        emit(
            21,
            id.unwrap_or(""),
            got.unwrap_or(""),
            &[],
            &[
                id.is_some() as u32,
                got.is_some() as u32,
                got.unwrap_or("").len() as u32,
            ],
        );
    }
    for text in [
        "#0000",
        "#ff0000",
        "#00112233",
        "transparent",
        "junk",
        "light-dark(#123,#456)",
        "url(#a) #ff0000",
        "url(#a) none",
        "url(#a) currentcolor",
    ] {
        let value = Paint::parse(text);
        if text.starts_with("url") {
            paint(text);
            continue;
        }
        let (tag, a, b) = match value {
            Some(Paint::Color(ColorValue::Fixed(c))) => (0, c.0, 0),
            Some(Paint::Color(ColorValue::LightDark(c, d))) => (1, c.0, d.0),
            None => (7, 0, 0),
            _ => unreachable!(),
        };
        emit(22, text, "", &[], &[tag, a, b]);
    }
    let [a, b, c] = PaintOrder::default().0;
    emit(
        23,
        "",
        "",
        &[],
        &[DashArray::MAX as u32, u32::from_le_bytes([a, b, c, 0])],
    );
}
fn geometry_values() {
    use exact_kernel_style::{NodeType, StyleProps};
    let env = Env::default();
    let vp = Viewport {
        width: 80.,
        height: 60.,
        env: &env,
    };
    let mut style = StyleProps::default();
    style.x = D::Points(3.);
    style.y = D::Percent(10.);
    style.width = D::Percent(75.);
    style.height = D::Points(20.);
    style.cx = D::Percent(50.);
    style.cy = D::Points(15.);
    style.r = D::Percent(10.);
    style.ry = D::Points(4.);
    let mut props = PropList::new();
    for (id, value) in [
        (PropId::X1, "10%"),
        (PropId::Y1, "bad"),
        (PropId::X2, "5"),
        (PropId::Y2, "25%"),
    ] {
        props.set(id, value.into());
    }
    for (node, text, rx, tag, used) in [
        (NodeType::SvgPath, "M2 3 L4 5 L", D::Auto, 0, None),
        (NodeType::SvgPath, "L2 3", D::Auto, 0, None),
        (NodeType::SvgPolygon, "", D::Auto, 0, None),
        (NodeType::SvgPolygon, "1,2", D::Auto, 0, None),
        (NodeType::SvgPolyline, "1,2", D::Auto, 0, None),
        (NodeType::SvgPolyline, "1,2 5,6", D::Auto, 0, None),
        (NodeType::SvgPolygon, "1,2 5,6 7,8", D::Auto, 0, None),
        (NodeType::SvgCircle, "", D::Auto, 0, None),
        (NodeType::SvgLine, "", D::Auto, 0, None),
        (NodeType::SvgRect, "", D::Auto, 0, None),
        (NodeType::SvgRect, "", D::Points(-1.), 2, Some(-1.)),
        (NodeType::SvgRect, "", D::Calc(0., -2.), 4, Some(-2.)),
        (NodeType::SvgRect, "", D::Percent(25.), 3, Some(20.)),
        (NodeType::SvgEllipse, "", D::Points(-1.), 2, Some(-1.)),
        (NodeType::SvgEllipse, "", D::Calc(0., -2.), 4, Some(-2.)),
        (NodeType::SvgEllipse, "", D::Points(0.), 2, Some(0.)),
        (
            NodeType::SvgEllipse,
            "",
            D::parse_calc("min(10%, 12px)").unwrap(),
            9,
            Some(8.),
        ),
        (NodeType::Svg, "", D::Auto, 0, None),
        (NodeType::SvgViewport, "", D::Auto, 0, None),
    ] {
        style.rx = rx;
        props.set(PropId::D, text.into());
        props.set(PropId::Points, text.into());
        let mut words = vec![
            node as u32,
            tag,
            used.is_some() as u32,
            (used.unwrap_or_default() as f32).to_bits(),
            vp.d(style.r.clone()).to_bits(),
        ];
        words.extend(shape_words(geometry(node, &props, &style, vp)));
        emit(24, text, "", &[], &words);
    }
    for text in ["", "M0 0 L3 4 Z", "M0 0 C0 1 1 1 1 0"] {
        let path = parse_d(text);
        let mut props = PropList::new();
        for authored in [
            None,
            Some(0.),
            Some(-1.),
            Some(2.),
            Some(1.25),
            Some(f64::INFINITY),
            Some(f64::NAN),
        ] {
            if let Some(v) = authored {
                props.set(PropId::PathLength, PropValue::Float(v));
            }
            let raw = authored.unwrap_or_default().to_bits();
            let mut words = vec![
                raw as u32,
                (raw >> 32) as u32,
                dash_scale(&path, &props).to_bits(),
            ];
            words.extend(shape_words(Some(path.clone())));
            emit(25, text, "", &[], &words);
        }
    }
}
fn provider_values() {
    use transform::*;
    let a = translate(2., -3.);
    let b = scale(2., 4.);
    let product = mul(a, b);
    let point = apply(product, (3., 4.));
    let mut words = vec![
        is_identity(IDENTITY) as u32,
        is_identity(product) as u32,
        point.0.to_bits(),
        point.1.to_bits(),
    ];
    for m in [a, b, product, invert(product).unwrap(), rotate(0.)] {
        words.extend(m.map(f32::to_bits));
    }
    emit(26, "", "", &[], &words);
    for s in [
        "none",
        "translate(3 5) scale(2 3)",
        "matrix(1 2 3 4 5 6)",
        "rotate(0)",
        "skewX(0)",
        "bad",
    ] {
        let Some(list) = TransformList::parse(s) else {
            emit(27, s, "", &[], &[]);
            continue;
        };
        let mut words = vec![list.0.len() as u32, list.is_finite() as u32];
        words.extend(list.matrix().map(f32::to_bits));
        for f in &list.0 {
            words.extend(f.matrix().map(f32::to_bits));
        }
        emit(27, s, &list.css(), &[], &words);
    }
    for text in ["", "0 0 0 1", "-1 -2 8 16"] {
        for preserve in ["", "none", "xMidYMin slice", "xMaxYMid meet"] {
            let matrix = view_box_transform(view(text), Some(preserve), 40., 20.);
            let words = matrix.map(|m| m.map(f32::to_bits));
            emit(
                28,
                text,
                preserve,
                &[],
                words.as_ref().map_or(&[][..], |w| &w[..]),
            );
        }
    }
}

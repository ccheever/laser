include!("effects_reference.inc");
fn emit(kind: u32, s: &str, t: &str, r: &[u8], w: &[u32]) {
    print!("effects ");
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
include!("effects_errors.inc");
use exact_kernel_style::gradient::{color_text, ColorText};
fn code(list: &[&str], err: &str) -> u32 {
    list.iter()
        .position(|&s| s == err)
        .unwrap_or_else(|| panic!("{err}")) as u32
}
fn request(kind: u32, s: &str, wire: bool) {
    st::fx_listen();
    let result = paint(kind, s);
    let mut trace = Vec::new();
    let mode = if wire {
        ColorText::Wire
    } else {
        ColorText::Css
    };
    for (word, reply) in st::fx_calls() {
        let mut t = String::new();
        if let Some(c) = reply {
            color_text(&mut t, c, mode)
        }
        trace.extend((word.len() as u32).to_le_bytes());
        trace.extend((t.len() as u32).to_le_bytes());
        trace.extend(word.as_bytes());
        trace.extend(t.as_bytes());
    }
    let mut text = String::new();
    let mut words = Vec::new();
    match result {
        Err(e) => words.push(code(PAINT, e)),
        Ok(rows) => {
            words.push(0);
            for row in &rows {
                words.extend(row.0)
            }
            match kind {
                1 => {
                    let x = BoxShadows::parse(s).unwrap();
                    text = if wire { x.wire() } else { x.css() }
                }
                2 => {
                    let x = TextShadow::parse(s).unwrap();
                    text = if wire { x.wire() } else { x.css() }
                }
                3 => {
                    if let Some(c) = rows[0].1 {
                        color_text(&mut text, c, mode)
                    }
                }
                _ => {
                    let x = SymbolPalette::parse(s).unwrap();
                    text = if wire { x.wire() } else { x.css() }
                }
            }
        }
    }
    emit(kind + 10, s, &text, &trace, &words)
}
fn value(row: usize, tag: u32, x: f64, s: &str) {
    let style = IDS[row];
    let v = typed(tag, x, s);
    let mut words = vec![
        row as u32,
        tag,
        x.to_bits() as u32,
        (x.to_bits() >> 32) as u32,
    ];
    let (item, y) = match space::f32_row(&v, style) {
        None => (0, 0),
        Some(Ok(n)) => (1, n.to_bits()),
        Some(Err(StyleValueError::WrongKind { style: i, expected })) => {
            assert_eq!(i, style);
            assert_eq!(expected, ROW[row]);
            (2, 0)
        }
        Some(Err(StyleValueError::BadTextStroke { style: i, reason })) => {
            assert_eq!(i, style);
            (3, code(PAINT, reason))
        }
        _ => unreachable!(),
    };
    words.extend([item, y]);
    emit(8, s, "", &[], &words)
}
fn color_test() {
    let mut props = StyleProps::default();
    let mut env = Env::default();
    for &shadow in &[true, false] {
        for grey in [
            0u32, 1, 10, 11, 16, 31, 32, 33, 48, 64, 75, 84, 128, 168, 208, 234, 235, 236, 238,
            248, 255,
        ] {
            let c = grey * 0x01010100 + 0xff;
            emit(
                15,
                "",
                "",
                &[],
                &[
                    c,
                    1,
                    shadow as u32,
                    st::inset_color(Some(Color(c)), shadow).0,
                ],
            )
        }
        for c in [
            None,
            Some(Color(0x00ff0080)),
            Some(Color(0xff000020)),
            Some(Color(0x000060ff)),
            Some(Color(0x101040ff)),
            Some(Color(0x336699ff)),
            Some(Color(0x000040ff)),
            Some(Color(0x400000ff)),
            Some(Color(0x004000ff)),
            Some(Color(0x000080ff)),
            Some(Color(0x0a0a40ff)),
            Some(Color(0x202000ff)),
            Some(Color(0x3a0000ff)),
            Some(Color(0x003a3aff)),
            Some(Color(0xe0e0f0ff)),
            Some(Color(0xf0e0e0ff)),
            Some(Color(0x00ff00ff)),
            Some(Color(0xff0000ff)),
        ] {
            emit(
                15,
                "",
                "",
                &[],
                &[
                    c.map_or(0, |c| c.0),
                    c.is_some() as u32,
                    shadow as u32,
                    st::inset_color(c, shadow).0,
                ],
            )
        }
        for rgb in [
            [0.; 3],
            [0.014443844; 3],
            [0.014443845; 3],
            [0.83077; 3],
            [0.830771; 3],
            [0.33; 3],
            [0.5; 3],
            [1.; 3],
            [4.; 3],
            [-0.2, 0.6, 1.1],
            [0., 0., 2.],
            [1., 0., 0.],
            [-1., 0., 0.],
        ] {
            let got = st::ks_fx_components(rgb, shadow);
            let mut w = vec![shadow as u32];
            for n in rgb.into_iter().chain(got) {
                w.extend([n.to_bits() as u32, (n.to_bits() >> 32) as u32])
            }
            emit(16, "", "", &[], &w)
        }
    }
    for i in 0..6 {
        for x in [
            -1.,
            -0.,
            0.,
            0.01,
            0.999,
            1.,
            1.999,
            2.,
            3.5,
            f32::NAN,
            f32::INFINITY,
        ] {
            for (cells, scale) in [
                (false, None),
                (false, Some(1.)),
                (false, Some(2.)),
                (true, Some(1.5)),
            ] {
                let sides = border(&mut props, &mut env, i, x, cells, scale);
                let mut w = vec![
                    i as u32,
                    x.to_bits(),
                    cells as u32,
                    scale.is_some() as u32,
                    scale.unwrap_or(0.).to_bits(),
                ];
                w.extend(sides.map(f32::to_bits));
                emit(17, "", "", &[], &w)
            }
        }
    }
}
fn check_sides() {
    let mut s = StyleProps::default();
    s.border_style_top = BorderStyle::Inset;
    s.border_style_right = BorderStyle::Inset;
    s.border_style_bottom = BorderStyle::Inset;
    s.border_style_left = BorderStyle::Inset;
    let current = ColorValue::Fixed(Color(0xff0000ff));
    let painted = s.border_colors(current);
    assert_eq!(painted[0], ColorValue::Fixed(Color(0x9a9a9aff)));
    assert_eq!(painted[1], ColorValue::Fixed(Color(0xeeeeeeff)));
    assert_eq!(painted[0], painted[3]);
    assert_eq!(painted[1], painted[2]);
    s.border_style_left = BorderStyle::Solid;
    s.border_color_top = ColorValue::parse_light_dark("CanvasText");
    s.border_color_right = Some(ColorValue::Profiled(42));
    s.border_color_bottom = st::wide::parse_wide(
        "light-dark(color(display-p3 1 0 0), color(rec2100-linear 4 4 4))",
    );
    let colors = s.border_colors(current);
    assert_eq!(colors[0], ColorValue::LightDark(Color(0x545454ff), Color(0xabababff)));
    assert_eq!(colors[1], ColorValue::Profiled(42));
    let ColorValue::Wide(id) = colors[2] else { panic!("lost wide color") };
    let value = st::wide::wide(id).unwrap();
    assert!(value.light.c[1] < 0.);
    let Some(ColorValue::Wide(original)) = s.border_color_bottom else { panic!("missing source") };
    let source = st::wide::wide(original).unwrap().dark.unwrap();
    assert_eq!(value.dark.unwrap().c.map(f64::to_bits), source.linear_srgb().map(f64::to_bits));
    assert_eq!(colors[3], current);
    let platform = ColorValue::parse_light_dark("-exact-platform-color(macos labelColor, #808080)").unwrap();
    s.border_color_top = Some(platform);
    s.border_color_right = Some(platform);
    let sides = s.border_colors(current);
    assert_eq!(sides[0], ColorValue::Fixed(Color(0x2c2c2cff)));
    assert_eq!(sides[1], ColorValue::Fixed(Color(0xd4d4d4ff)));
}

fn main() {
    let filters=exact_kernel_style::svg::filter::FilterList::parse("blur(2px) contrast() grayscale() sepia() saturate()").unwrap();
    assert_eq!(filters.0.len(),5);
    assert_eq!(BackdropFilter::check("none").unwrap_err(),
        "`backdrop-filter` is not linked into this artifact (LLP 1053.000 §2)");
    st::link_backdrop_filter();
    st::link_backdrop_filter();
    assert!(BackdropFilter::check("none").unwrap().is_none());
    assert!(!BackdropFilter::check("blur()").unwrap().is_none());
    assert_eq!(space::RotateAxis::default().0.map(f32::to_bits), [0,0,1.0f32.to_bits()]);
    assert!(!space::RotateAxis::default().is_3d());
    assert!(space::RotateAxis::parse("y 30deg").unwrap().is_3d());
    let native = st::effects::parse("", |_| |_| Some(1u32)).unwrap_or_default();
    let before = st::fx_web::parse("", |_| |_| Some(2u32)).unwrap_or_default();
    st::fx_web::link();
    let after = st::fx_web::parse("", |_| |_| Some(2u32)).unwrap_or_default();
    emit(18, "", "", &[], &[native, before, after]);
    for line in include_str!("effects_cases.inc").lines() {
        let (tag, s) = line.split_once(' ').unwrap_or((line, ""));
        let s = s
            .replace("\\s", " ")
            .replace("\\t", "\t")
            .replace("\\v", "\x0b")
            .replace("\\n", "\n");
        let s = &*s;
        match tag {
            "s" => {
                for kind in 1..=6 {
                    let v = vector(kind, s);
                    let t = if kind == 3 {
                        space::RotateAxis::parse(s)
                            .map(|a| a.css())
                            .unwrap_or_default()
                    } else {
                        String::new()
                    };
                    emit(kind, s, &t, &[], v.as_ref().map_or(&[][..], |v| &v[..]))
                }
                for row in 0..7 {
                    value(row, 3, 0., s)
                }
            }
            "b" => match BackdropFilter::check(s) {
                Err(e) => emit(7, s, "", &[], &[code(BACK, e)]),
                Ok(v) => {
                    let mut w = vec![v.0.len() as u32];
                    w.extend(ops(&v));
                    emit(7, s, &v.css(), &[], &w)
                }
            },
            "p" => {
                for kind in 1..=4 {
                    request(kind, s, false);
                    request(kind, s, true)
                }
            }
            _ => panic!("{line}"),
        }
    }
    for n in [f32::NEG_INFINITY, -1., -0., 0., 1., f32::INFINITY, f32::NAN] {
        let v = BackdropFilter(vec![BackdropOp::Blur(n), BackdropOp::Saturate(1.)]);
        emit(9, "", "", &[], &[n.to_bits(), v.is_finite() as u32])
    }
    for row in 0..7 {
        for tag in 0..=2 {
            for x in [
                f64::NEG_INFINITY,
                -1.,
                -0.9,
                -1e-99,
                -0.,
                0.,
                0.9,
                1.,
                1.00000001,
                1e100,
                f64::INFINITY,
                f64::NAN,
            ] {
                value(row, tag, x, "")
            }
        }
    }
    check_sides();
    color_test();
}

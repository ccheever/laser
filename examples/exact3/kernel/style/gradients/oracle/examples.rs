use exact_kernel_style::{gradient::*, style, Color, ColorValue};
include!("gradients_reference.inc");
fn u32s(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|w| w.to_le_bytes()).collect()
}
fn u64s(v: &[u64]) -> Vec<u8> {
    v.iter().flat_map(|w| w.to_le_bytes()).collect()
}
fn emit(mode: u32, meta: u32, s: &[u8], t: &[u8], trace: &[u8]) {
    print!("gradients ");
    let head = u32s(&[
        mode,
        meta,
        u32::try_from(s.len()).unwrap(),
        u32::try_from(t.len()).unwrap(),
        u32::try_from(trace.len()).unwrap(),
    ]);
    for b in head.iter().chain(s).chain(t).chain(trace) {
        print!("{b:02x}")
    }
    println!()
}
fn geometry(g: Geometry) -> [u32; 5] {
    let (k, (a, b), (c, d)) = match g {
        Geometry::Linear { start, end } => (0, start, end),
        Geometry::Conic { center, from } => (1, center, (from, 0.)),
        Geometry::Radial { center, radii } => (2, center, radii),
    };
    [k, a.to_bits(), b.to_bits(), c.to_bits(), d.to_bits()]
}
fn image(s: &str, mask: bool) {
    style::ks_collect(true);
    let answer = if mask {
        BackgroundImage::check_mask(s)
    } else {
        BackgroundImage::check(s)
    };
    let trace = style::ks_collect(false);
    let mut t = vec![];
    let error = answer.is_err();
    match answer {
        Err(e) => t.extend_from_slice(e.as_bytes()),
        Ok(m) => {
            t.extend_from_slice(&(u32::try_from(m.layers().len()).unwrap()).to_le_bytes());
            for g in m.layers() {
                t.extend(u32s(&packed_kind(g.kind)));
                let how = g
                    .interpolation
                    .map_or(0, |h| 1 + (h.space as u32) | ((h.hue as u32) << 8));
                t.extend(u32s(&[
                    how,
                    g.repeating as u32,
                    u32::try_from(g.stops.len()).unwrap(),
                ]));
                t.extend(u64s(&positions(&g.stops)));
                if !mask {
                    for (w, h) in [(137.5, 84.), (0., 0.), (-3., 24.5)] {
                        drawing(g, w, h)
                    }
                }
            }
        }
    }
    emit(2 + mask as u32, error as u32, s.as_bytes(), &t, &trace)
}
fn drawing(g: &Gradient, w: f32, h: f32) {
    if let GradientKind::Linear(d) = g.kind {
        let (tag, value) = encoded_direction(d);
        let ([x, y], corner) = d.axis();
        emit(
            4,
            tag,
            &value.to_le_bytes(),
            &u32s(&[x.to_bits(), y.to_bits(), corner as u32]),
            &[],
        )
    }
    let mut a = u32s(&packed_kind(g.kind));
    a.extend(u32s(&[w.to_bits(), h.to_bits()]));
    emit(5, 0, &a, &u32s(&geometry(g.geometry(w, h))), &[]);
}
fn ramp(v: &[(f32, Color)]) {
    emit(
        6,
        0,
        &u64s(&pixels(v)),
        &u64s(&pixels(&premultiplied_ramp(v))),
        &[],
    );
}
fn place(s: &str, w: f32, h: f32) {
    let image = BackgroundImage::check(s).unwrap();
    let mut g = image.gradient().unwrap().clone();
    for (i, stop) in g.stops.iter_mut().enumerate() {
        stop.color = ColorValue::Fixed(Color(
            [0x1080ff40, 0xf00711ff, 0x00ff0080, 0x9988cc00][i % 4],
        ));
    }
    let mut input = u32s(&geometry(g.geometry(w, h)));
    input.extend(u64s(&positions(&g.stops)));
    let colors = g
        .stops
        .iter()
        .map(|s| match s.color {
            ColorValue::Fixed(c) => c.0,
            _ => unreachable!(),
        })
        .collect::<Vec<_>>();
    if g.repeating && w == 0. && std::env::args().len() == 1 {
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .arg(s)
            .output()
            .unwrap();
        if !child.status.success() {
            let stderr = String::from_utf8(child.stderr).unwrap();
            let why = stderr
                .lines()
                .find(|line| line.starts_with("index out of bounds:"))
                .unwrap_or_else(|| panic!("{stderr}"));
            emit(
                7,
                4 | (g.repeating as u32) | ((g.needs_box() as u32) << 1),
                &input,
                why.as_bytes(),
                &u32s(&colors),
            );
            return;
        }
    }
    let (ramp, geom) = g.placed(w, h, false);
    let mut t = u32s(&geometry(geom));
    let stops = ramp
        .stops
        .iter()
        .map(|s| {
            assert_eq!(s.unit, StopUnit::Percent);
            (s.at, s.color.resolve(false))
        })
        .collect::<Vec<_>>();
    t.extend(u64s(&pixels(&stops)));
    emit(
        7,
        (g.repeating as u32) | ((g.needs_box() as u32) << 1),
        &input,
        &t,
        &u32s(&colors),
    )
}
// Exercise authored values directly, including signed motion lanes and
// IDs which must never be looked up for an ordinary placement.
fn typed_placement(case: u32, dark: bool) {
    use ColorValue::*;
    use StopUnit::*;
    let tiny = case == 4;
    let colors = if tiny {
        vec![
            LightDark(Color(0x102030ff), Color(0x3f0f1f20)),
            Wide(523),
            Wide(91),
            Fixed(Color(0xfefcfaf0)),
        ]
    } else {
        vec![
            Fixed(Color(0xffffffff)),
            LightDark(Color(0x011ce088), Color(0xabcdef99)),
            Role(255),
            Platform(65535),
            Wide(548),
            Moving([-32768, -7, 32767], 145),
            Profiled(61239),
        ]
    };
    let mut g = Gradient {
        kind: GradientKind::Linear(Direction::Angle(90.)),
        repeating: case >= 2,
        interpolation: Some(exact_color::Interpolation::OKLAB),
        stops: colors
            .into_iter()
            .enumerate()
            .map(|(i, color)| Stop {
                color,
                unit: match (case, i) {
                    (1, 1) => Auto,
                    (1, 3) => Px,
                    _ => Percent,
                },
                at: match case {
                    0 if i == 0 => -0.0,
                    3 => 25.0,
                    4 => i as f32 / 4096.,
                    _ => i as f32 * 8.,
                },
            })
            .collect(),
    };
    let mut input = u32s(&geometry(g.geometry(125., 76.)));
    input.extend(u64s(&positions(&g.stops)));
    for s in &g.stops {
        input.extend(u32s(&authored(s.color)))
    }
    let calls = std::cell::RefCell::new(vec![]);
    let (placed, geom) = g.placed_with(125., 76., dark, &|id| {
        calls.borrow_mut().push(id);
        None
    });
    assert!(!placed.repeating);
    assert_eq!(placed.kind, g.kind);
    let mut t = u32s(&geometry(geom));
    t.extend(u32s(&[placed.interpolation.is_some() as u32]));
    if let Some(h) = placed.interpolation {
        assert_eq!(Some(h), g.interpolation)
    }
    for s in &placed.stops {
        assert_eq!(s.unit, Percent);
        t.extend(u32s(&[s.at.to_bits()]));
        t.extend(u32s(&authored(s.color)));
    }
    let mut trace = vec![];
    if tiny {
        assert_eq!(&*calls.borrow(), &[523, 91]);
        // Record the arguments and answer of the external gradient resolver.
        g.repeating = false;
        for (i, s) in g.stops.iter_mut().enumerate() {
            s.at = (i as f32 / 3.) * 100.
        }
        trace.extend(u64s(&positions(&g.stops)));
        trace.extend(u64s(&pixels(&g.resolved_with(dark, &|_| None))));
    } else {
        assert!(calls.borrow().is_empty());
    }
    emit(8, (case >= 2) as u32, &input, &t, &trace)
}

fn main() {
    if let Some(s) = std::env::args().nth(1) {
        place(&s, 0., 0.);
        return;
    }

    for case in 0..=4 {
        typed_placement(case, false)
    }
    typed_placement(4, true);
    for hex in include_str!("gradients_cases.inc").lines() {
        let b = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect::<Vec<_>>();
        let s = std::str::from_utf8(&b).unwrap();
        image(s, false);
        image(s, true);
        emit(1, 0, &b, refused_function(s).unwrap_or("").as_bytes(), &[])
    }
    for s in [
        "",
        " ",
        ",",
        ",,a,b,",
        "a (b c, d) e",
        "a,b(c,d), e",
        " , 🫛,a) , x(,y",
        " a\r\nb\t \x0c\x0b c\u{2003} ",
        "a🍏b🍏c🍏",
        "(x,y)(a b)z",
        ")x,y(",
    ] {
        for c in [',', ' ', '(', ')', '🍏', '\t'] {
            let mut t = vec![];
            for p in split_top(s, c) {
                t.extend_from_slice(&(u32::try_from(p.len()).unwrap()).to_le_bytes());
                t.extend_from_slice(p.as_bytes())
            }
            emit(0, c as u32, s.as_bytes(), &t, &[])
        }
    }
    for angle in [
        -0.0,
        0.,
        -45.,
        90.,
        180.,
        0.125,
        1e10,
        f32::MAX,
        -1e30,
        359.5,
    ] {
        let g = Gradient {
            kind: GradientKind::Linear(Direction::Angle(angle)),
            interpolation: None,
            repeating: false,
            stops: vec![],
        };
        drawing(&g, 64., 123.);
    }
    ramp(&[]);
    for v in [
        vec![0],
        vec![0xff770000],
        vec![0xff9900ff, 0, 0x010101ff],
        vec![0, 0xffffffff, 0],
        vec![0, 0, 0x02020300, 0x11223388],
        vec![0x01020304, 0x020305ff, 0x01020304],
        vec![0xff0000ff, 0xff000080, 0xdf800080],
        vec![1, 0xff8800ff, 0x10203080, 0xff00ff00, 0x77777700],
    ] {
        ramp(
            &v.iter()
                .enumerate()
                .map(|(i, &c)| (i as f32 * 0.291, Color(c)))
                .collect::<Vec<_>>(),
        )
    }
    for s in [
        "linear-gradient(red,blue)",
        "linear-gradient(red 20px,green,blue 80%)",
        "linear-gradient(to right,red -20px,blue 190px)",
        "radial-gradient(ellipse 20px 15px,red 5px,blue 20px,green 30px)",
        "repeating-linear-gradient(red 0%,blue 0%)",
        "repeating-linear-gradient(red 35%,green 50%,blue 70%)",
        "repeating-linear-gradient(to right,red 0 20px,green 20px 40px)",
        "repeating-linear-gradient(-45deg,transparent 0 4.243px,#e6e6e6 4.243px 5.657px)",
        "repeating-linear-gradient(red 0%,green 0.0001%,blue 0.001%)",
        "repeating-linear-gradient(red 0%,blue 100%)",
        "repeating-linear-gradient(red 80%,blue 20%)",
        "repeating-linear-gradient(to right,red -10px,green 10px,blue 21px)",
    ] {
        for (w, h) in [
            (100., 70.),
            (200., 50.),
            (0., 0.),
            (0.01, 0.01),
            (0.00999, 0.00999),
        ] {
            place(s, w, h)
        }
    }
    rendering();
}
fn paint(c: ColorValue, mode: ColorText) {
    let [tag, a, b, c2, d] = authored(c);
    let mut text = String::new();
    if mode == ColorText::Css {
        color_css(&mut text, c)
    } else {
        color_text(&mut text, c, mode)
    }
    let provider = source_text(c, mode);
    emit(
        10,
        tag,
        &u32s(&[a, b, c2, d]),
        text.as_bytes(),
        provider.as_bytes(),
    );
}
fn print_layers(image: &BackgroundImage, mode: ColorText) {
    let mut headers = vec![];
    let mut points = vec![];
    let mut text = String::new();
    for g in image.layers() {
        headers.extend(layer_header(g));
        for s in &g.stops {
            paint(s.color, mode);
            let start = text.len();
            color_text(&mut text, s.color, mode);
            points.extend(u64s(&[packed_point(s.at, s.unit as u32)]));
            points.extend(u32s(&[u32::try_from(text.len() - start).unwrap()]));
        }
    }
    let rendered = if mode == ColorText::Css {
        image.css()
    } else {
        image.wire()
    };
    if image.layers().len() == 1 {
        let g = image.gradient().unwrap();
        assert_eq!(
            rendered,
            if mode == ColorText::Css {
                g.css()
            } else {
                g.wire()
            }
        );
    }
    let mut input = u32s(&headers);
    input.extend(points);
    emit(
        9,
        u32::try_from(headers.len()).unwrap(),
        &input,
        rendered.as_bytes(),
        text.as_bytes(),
    );
}
fn samples(g: &Gradient, dark: bool) {
    let rows: Vec<_> = g
        .stops
        .iter()
        .flat_map(|s| response(s, dark, &style::wide::wide, true, |c, d| c.resolve(d).0))
        .collect();
    let mut t = u32s(&[
        method_code(g.interpolation(dark)),
        g.is_scheme_aware() as u32,
    ]);
    let raw = g.interpolated(dark);
    let pixels = g.resolved(dark);
    if let Some(r) = &raw {
        assert_eq!(r.len(), pixels.len())
    }
    for (i, (at, c)) in pixels.into_iter().enumerate() {
        t.extend(u64s(&[packed_point(at, c.0)]));
        if let Some(r) = &raw {
            let (p, rgb, a) = r[i];
            assert_eq!(at.to_bits(), p.to_bits());
            t.extend(u64s(&rgb.map(f64::to_bits)));
            t.extend(u64s(&[a.to_bits()]));
        } else {
            t.extend([0; 32])
        }
    }
    emit(
        11,
        method_code(g.interpolation) | ((dark as u32) << 16),
        &u64s(&rows),
        &t,
        &[],
    );
}
fn rendering() {
    link();
    for c in [
        ColorValue::Moving([-32768, -1, 32767], 145),
        ColorValue::Moving([0, 2048, 8192], 255),
        ColorValue::Wide(u16::MAX),
        ColorValue::Profiled(u16::MAX),
        ColorValue::Role(u8::MAX),
        ColorValue::Platform(u16::MAX),
    ] {
        paint(c, ColorText::Css);
    }
    for hex in include_str!("gradients_cases.inc").lines() {
        let b = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect::<Vec<_>>();
        let s = std::str::from_utf8(&b).unwrap();
        if let Some(m) = BackgroundImage::parse(s) {
            print_layers(&m, ColorText::Css);
            print_layers(&m, ColorText::Wire);
            for g in m.layers() {
                if g.stops.len() <= 4 {
                    samples(g, false);
                    if g.is_scheme_aware() {
                        samples(g, true)
                    }
                }
            }
        }
    }
    for space in [
        "srgb",
        "srgb-linear",
        "display-p3",
        "display-p3-linear",
        "a98-rgb",
        "prophoto-rgb",
        "rec2020",
        "lab",
        "oklab",
        "xyz-d50",
        "xyz-d65",
        "hsl increasing hue",
        "hwb decreasing hue",
        "lch shorter hue",
        "oklch longer hue",
    ] {
        let m = BackgroundImage::check(&format!("linear-gradient(in {space},#6af7 20%,#ef0c 80%)"))
            .unwrap();
        print_layers(&m, ColorText::Css);
        samples(m.gradient().unwrap(), false);
    }
    for s in [
        "linear-gradient(in srgb,red,red)",
        "linear-gradient(in oklab,red 40%,blue 40%)",
        "linear-gradient(in srgb, rgb(none 0 0) 10%, rgb(0 none 0) 45%, rgb(0 0 none) 80%)",
        "linear-gradient(light-dark(white,color(display-p3 1 0 0)),blue)",
        "linear-gradient(rgb(none 0 0),red)",
        "linear-gradient(black 2px, white,blue 80%)",
    ] {
        let m = BackgroundImage::check(s).unwrap();
        samples(m.gradient().unwrap(), true);
    }
    let mut g = BackgroundImage::check("linear-gradient(in srgb, red 20%, blue 80%)")
        .unwrap()
        .gradient()
        .unwrap()
        .clone();
    g.stops[0].color = ColorValue::Wide(u16::MAX);
    samples(&g, false);
    g.interpolation = None;
    samples(&g, false);
    g.interpolation = Some(exact_color::Interpolation::OKLAB);
    g.stops[1].color = ColorValue::Wide(u16::MAX);
    samples(&g, false);
    g.stops.clear();
    samples(&g, false);
}

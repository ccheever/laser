use exact_kernel_style::{
    clip::ClipPath,
    corner::{self, Corner, CornerShape},
    shape::{BasicShape, ShapeLength, ShapeOutside, ShapeRadius},
    svg::Seg,
};
fn u(x: usize) -> u32 {
    x.try_into().unwrap()
}
fn emit(tag: u32, status: u32, detail: u32, aux: u32, s: &str, answer: &str, more: &[u32]) {
    let mut data = Vec::new();
    for x in [
        tag,
        status,
        detail,
        aux,
        u(s.len()),
        u(answer.len()),
        u(more.len()),
    ] {
        data.extend(x.to_le_bytes())
    }
    data.extend(s.as_bytes());
    data.extend(answer.as_bytes());
    for x in more {
        data.extend(x.to_le_bytes())
    }
    print!("shapes ");
    for c in data {
        print!("{c:02x}")
    }
    println!();
}
fn geometry(v: &BasicShape) -> Vec<u32> {
    fn length(v: ShapeLength) -> [u32; 2] {
        match v {
            ShapeLength::Px(x) => [x.to_bits(), 0],
            ShapeLength::Percent(x) => [x.to_bits(), 1],
        }
    }
    fn radius(v: ShapeRadius) -> [u32; 2] {
        match v {
            ShapeRadius::Length(x) => length(x),
            ShapeRadius::Closest => [0, 2],
            ShapeRadius::Farthest => [0, 3],
        }
    }
    let mut w = vec![];
    match v {
        BasicShape::None => w.extend([0, 0, 0, 0]),
        BasicShape::Circle {
            radius: r,
            position,
        } => {
            w.extend([1, 0, 0, 0]);
            w.extend(radius(*r));
            w.extend(radius(ShapeRadius::Closest));
            for p in position {
                w.extend(length(*p))
            }
        }
        BasicShape::Ellipse { radii, position } => {
            w.extend([2, 0, 0, 0]);
            for r in radii {
                w.extend(radius(*r))
            }
            for p in position {
                w.extend(length(*p))
            }
        }
        BasicShape::Inset { edges, radius } => {
            w.extend([3, 0, 0, 0]);
            for p in edges {
                w.extend(length(*p))
            }
            w.extend(length(*radius))
        }
        BasicShape::Polygon { points, evenodd } => {
            w.extend([4, 0, *evenodd as u32, 0]);
            for (x, y) in points.iter() {
                w.extend(length(*x));
                w.extend(length(*y))
            }
        }
    }
    w
}
fn payload(v: &ClipPath) -> Vec<u32> {
    if let Some(id) = v.url() {
        return id.bytes().map(u32::from).collect();
    }
    let mut w = vec![];
    for (verb, args) in v.commands() {
        w.extend([*verb as u32, u(args.len())]);
        w.extend(args.iter().copied().map(float_bits));
    }
    w
}
fn sample(s: &str) {
    let a = CornerShape::check(s);
    assert_eq!(a.ok(), CornerShape::parse(s));
    match a {
        Ok(v) => {
            let mut words = vec![];
            for x in v.0 {
                match x {
                    Corner::Superellipse(n) => words.extend([n.to_bits(), 0]),
                    Corner::AppleContinuous => words.extend([0, 1]),
                }
            }
            emit(
                0,
                0,
                u(v.is_round() as usize) + 2 * u(v.is_apple_continuous() as usize),
                0,
                s,
                &v.css(),
                &words,
            );
        }
        Err(e) => {
            let status=match e{
 "superellipse( needs its )"=>1,
 "one to four corner shapes"=>2,
 "round, squircle, square, bevel, scoop, notch, superellipse(<number>) or -exact-continuous"=>3,
 "superellipse() takes a number, infinity or -infinity"=>4,
 _=>panic!("{e}")
 };
            emit(0, status, 0, 0, s, e, &[])
        }
    }
    match ShapeOutside::parse(s) {
        Some(v) => emit(
            1,
            1,
            v.is_none() as u32,
            0,
            s,
            &v.css(),
            &geometry(v.shape()),
        ),
        None => emit(1, 0, 0, 0, s, "", &[]),
    }
    match ClipPath::parse(s) {
        Some(v) => emit(
            2,
            1,
            v.rule() as u32,
            u(v.commands().len()),
            s,
            &v.css(),
            &payload(&v),
        ),
        None => emit(2, 0, 0, 0, s, "", &[]),
    }
}
// Only NaN sign and payload may differ across targets.
fn float_bits(value: f32) -> u32 {
    if value.is_nan() {
        f32::NAN.to_bits()
    } else {
        value.to_bits()
    }
}
fn draw(s: &str, a: [f32; 16], inner: bool) {
    let v = CornerShape::check(s).unwrap();
    let rect = (a[0], a[1], a[2], a[3]);
    let radii = std::array::from_fn(|i| (a[4 + 2 * i], a[5 + 2 * i]));
    let path = if inner {
        corner::inner_outline(rect, radii, a[12..].try_into().unwrap(), &v)
    } else {
        corner::outline(rect, radii, &v)
    };
    let mut words = a.map(f32::to_bits).to_vec();
    for seg in &path.0 {
        words.extend(match seg {
            Seg::Move(x, y) => [1, float_bits(*x), float_bits(*y)],
            Seg::Line(x, y) => [2, float_bits(*x), float_bits(*y)],
            Seg::Close => [4, 0, 0],
            _ => unreachable!(),
        })
    }
    emit(
        3,
        inner as u32,
        float_bits(corner::apple_radius_limit(a[2], a[3])),
        u(path.0.len()),
        s,
        "",
        &words,
    );
}
fn main() {
    corner::link();
    exact_kernel_style::style::link_effects();
    assert!(CornerShape::default().is_round());
    assert_eq!(
        ShapeOutside::default(),
        ShapeOutside::parse("none").unwrap()
    );
    assert_eq!(ClipPath::default(), ClipPath::parse("none").unwrap());
    for (i, (name, code, source)) in corner::KEYWORDS.into_iter().enumerate() {
        let words = match code {
            Corner::Superellipse(x) => [x.to_bits(), 0],
            Corner::AppleContinuous => [0, 1],
        };
        emit(4, u(i), 0, 0, name, source, &words)
    }
    emit(
        5,
        corner::APPLE_EXTENT.to_bits(),
        corner::APPLE_ON_THE_WEB.0.to_bits(),
        corner::APPLE_ON_THE_WEB.1.to_bits(),
        "",
        "",
        &[],
    );
    let points = (0..64)
        .map(|i| format!("{i} {i}"))
        .collect::<Vec<_>>()
        .join(",");
    sample(&format!("polygon({points})"));
    sample(&format!("polygon({points}, 65 65)"));
    sample(&format!("url(#{})", "ä".repeat(90)));
    for (a, b) in [
        ("circle()", "circle(at center)"),
        ("inset(0)", "inset(-0)"),
        ("polygon(1 2)", "polygon(2 1)"),
        ("circle(5%)", "circle(5px)"),
        ("url(#a)", "url(#b)"),
        ("path('M0 0')", "path('M-0 0')"),
        ("path('M0 0')", "path('M1 0')"),
        ("none", "inset(0)"),
    ] {
        emit(
            6,
            (ShapeOutside::parse(a) == ShapeOutside::parse(b)) as u32,
            (ClipPath::parse(a) == ClipPath::parse(b)) as u32,
            0,
            a,
            b,
            &[],
        );
    }
    for s in [
        "round round round round superellipse()",
        "round round round round round superellipse(",
        "round round round round round bad",
        "superellipse(1e39) bad(",
        "bad superellipse(",
        "superellipse(1)superellipse(2)superellipse(3)superellipse(4)superellipse(5)",
        "inset(0 round -1e-45px)",
        "ellipse(-1e-45% 0)",
        "ellipse(-0% 0)",
        "circle(0 at center 1px)",
        "polygon(nonzero, 1 2, 3 4 5)",
        "polygon(evenodd, -0 +0, 5e-46 -1e-45)",
        "path('M0 0\")",
        "path(nonzero, 'M1 1L0')",
        "path(evenodd, 'M0 0' 'L1 1')",
        "path(bad, 'M0 0')",
        "url(##)",
        "url('#')",
    ] {
        sample(s)
    }
    for s in include_str!("shapes_cases.inc").lines() {
        sample(s)
    }
    for s in [
        "",
        " ",
        "\u{2000}RoUnD\u{2001}",
        "superellipse(0)round",
        "round round round round bad",
        "round round round round (",
        "superellipse(-0) bevel",
        "a)b(",
        "SUPERELLIPSE(\u{a0}1E+0 )",
        "superellipse(inf)",
        "superellipse(+infinity)",
        "superellipse(-infinity)",
        "superellipse(1e39)",
        "superellipse(1e-45)",
        "superellipse(1.5) superellipse(-0.75)",
        "superellipse(3.4028235e38)",
        "circle(-0px)",
        "ellipse(40% 20px at center)",
        "circle(1.0PX AT 0 20%)",
        "polygon(nonzero, -1.2e-4 0,5px 8%)",
        "polygon(evenodd,1 2, 3 4)",
        "path('M0 1A251.214e13 6 45 0 1 2 3')",
        "path('M 1 2 H 4 V 8 Q 1 2 4 5 Z')",
        "path(evenodd, \"M0,0 l2,2z\")",
        "url( '#a b' )",
        "URL(#ü)",
        "url(#a) none",
        "url(#)",
        "url(#x",
        "path('M1,2'')",
        "path(nonzero,)",
        "path( )",
        "path('')",
        "path('M0,0)",
        "path(evenOdd, 'M0,0')",
        "path(nonzero, 'M0,0')",
    ] {
        sample(s)
    }
    for count in [0, 1, 2, 3, 4, 5, 15, 16, 17, 63, 64, 65] {
        sample(&format!("polygon({})", vec!["1 2"; count].join(",")));
        sample(&format!("path('M0 0{}')", "L2 3".repeat(count)));
    }
    for unit in [
        "1",
        "1px",
        "-0%",
        "2.5e3",
        "-1",
        "0",
        "3.4028235e38",
        "1.17549435e-38",
    ] {
        for suffix in ["", " at center", " at -2 3%", " at 5", " at 0 0 0"] {
            sample(&format!("circle({unit}{suffix})"));
            sample(&format!("ellipse({unit} farthest-side{suffix})"));
        }
        for i in 0..6 {
            sample(&format!("inset({} round {unit})", vec![unit; i].join(" ")))
        }
    }
    for word in [
        "round",
        "squircle",
        "bevel",
        "scoop",
        "square",
        "notch",
        "superellipse(0.5)",
        "-exact-continuous",
        "superellipse(-0)",
        "superellipse(-0.5)",
        "superellipse(3.1)",
        "superellipse(-2.5)",
        "superellipse(1e-4)",
        "superellipse(19)",
        "superellipse(-30)",
        "scoop round -exact-continuous square",
    ] {
        let mut a = [
            10., 20., 100., 60., 12., 12., 12., 12., 12., 12., 12., 12., 2., 4., 2., 4.,
        ];
        draw(word, a, false);
        a[4..12].fill(20.);
        a[..4].copy_from_slice(&[0., 0., 100., 100.]);
        draw(word, a, false);
        a[..4].copy_from_slice(&[0., 0., 100., 50.]);
        a[4..12].fill(16.);
        draw(word, a, true);
        a[4..12].copy_from_slice(&[2., 0., 7., 6., 8., 4., 0., 1.]);
        draw(word, a, true);
    }
    for r in [f32::INFINITY, f32::from_bits(0xffc01234), 12.000001, 96.00001] {
        let mut a = [0.; 16];
        a[2..6].copy_from_slice(&[200., 200., r, 1.]);
        draw("round", a, false);
        draw("-exact-continuous", a, false);
    }
    for r in [
        0., -1., 0.5, 10., 10.0001, 12., 12.01, 20., 59.99, 60., 60.01, 95., 96., 97., 512.,
    ] {
        for word in ["round", "-exact-continuous"] {
            draw(
                word,
                [0., 0., 200., 200., r, r, r, r, r, r, r, r, 0., 0., 0., 0.],
                false,
            );
        }
    }
    draw(
        "-exact-continuous",
        [
            0., 0., 30., 30., 20., 20., 20., 20., 20., 20., 20., 20., 0., 0., 0., 0.,
        ],
        false,
    );
    for word in ["-exact-continuous", "squircle", "round", "notch", "square"] {
        for inner in [false, true] {
            draw(
                word,
                [
                    -3., 10., 120., 37.3, 3.1, 15., 8., 4., 5., 2., 10., 4., 1., 5., 2., 2.,
                ],
                inner,
            );
            draw(
                word,
                [
                    1., -1., 4., 2., 2., 3., 4., 5., 6., 7., 8., 9., 3., 2., 3., 2.,
                ],
                inner,
            );
        }
    }
}

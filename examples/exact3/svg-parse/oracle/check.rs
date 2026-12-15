use exact_svg_parse as r;
mod k {
    include!(concat!(env!("D"), "/abi/svg.rs"));
}

fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
fn hex() {
    let mut seed = 0x535647;
    for s in [
        "#ff0088",
        "#ddeeff",
        "#0000",
        "#00000000",
        "",
        "#abcd0",
        "#éé",
        " #abc",
    ] {
        compare_hex(s);
    }
    for i in 0..4096 {
        let v = next(&mut seed);
        let s = format!("#{v:08X}");
        compare_hex(&s[..1 + i % 9]);
        let [a, b, c, d] = v.to_be_bytes();
        assert_eq!(
            k::svg_pack_rgba(a, b, c, d).unwrap(),
            r::color::pack_rgba(a, b, c, d)
        );
    }
    println!("4104 hex and 4096 pack cases");
}
fn compare_hex(s: &str) {
    assert_eq!(
        k::svg_parse_hex(s.as_bytes()).unwrap(),
        r::parse_hex(s).map_or(0, |v| (1 << 32) | u64::from(v)),
        "{s}"
    );
}
fn main() {
    paths();
    transforms();
    boxes();
    colours();
    ids();
    hex();
    generated();
}

fn ids() {
    for v in 0..=255u8 {
        let node = r::NodeType::from_wire(v);
        let id = u32::from(v);
        assert_eq!(
            k::svg_node(id).unwrap(),
            node.map_or(u32::MAX, |x| x as u32)
        );
        assert_eq!(
            k::svg_element(id).unwrap(),
            node.is_some_and(|x| x.is_svg_element())
        );
        let mut bytes = [0; 20];
        let n = k::svg_tag(id, &mut bytes).unwrap() as usize;
        assert_eq!(
            &bytes[..n],
            node.and_then(|x| x.svg_tag()).unwrap_or("").as_bytes()
        );
    }
    for id in 0..=65535u32 {
        assert_eq!(
            k::svg_prop(id).unwrap(),
            r::PropId::from_wire(id as u16).map_or(u32::MAX, |x| x as u32)
        );
        assert_eq!(
            k::svg_style(id).unwrap(),
            r::StyleId::from_bit(id).map_or(u32::MAX, |x| x as u32)
        );
    }
    assert_eq!(k::svg_style(u32::MAX).unwrap(), u32::MAX);
    for role in r::COLOR_ROLES {
        assert!(k::svg_role(role.as_bytes()).unwrap());
    }
    println!("256 nodes, 65536 props, 65537 style bits and 44 roles");
}

fn colour(s: &str) {
    use r::{ParsedColor as C, SvgPaint as P};
    let text = s.as_bytes();
    let check = |p: k::SvgPaint, v: Option<P>| {
        let expected = match v {
            None => (0, 0, 0),
            Some(P::Color(C::Fixed(a))) => (1, a, 0),
            Some(P::Color(C::LightDark(a, b))) => (2, a, b),
            Some(P::Color(C::Unsupported(why))) => (
                match why {
                    "role" => 3,
                    "platform" => 4,
                    "profiled" => 5,
                    "wide-gamut" => 6,
                    _ => panic!(),
                },
                0,
                0,
            ),
            Some(P::None) => (7, 0, 0),
            Some(P::CurrentColor) => (8, 0, 0),
            Some(P::Url(id)) => {
                assert_eq!(&s[p.a as usize..p.b as usize], id);
                (9, p.a, p.b)
            }
        };
        assert_eq!((p.kind, p.a, p.b), expected, "{s}");
    };
    check(k::svg_parse_paint(text).unwrap(), P::parse(s));
    check(
        k::svg_parse_color_value(text).unwrap(),
        r::parse_color_value(s).map(P::Color),
    );
    assert_eq!(
        k::svg_parse_srgb(text).unwrap(),
        r::parse_srgb(s).map_or(0, |v| 1 << 32 | u64::from(v)),
        "{s}"
    );
    assert_eq!(
        k::svg_top_level_comma(text).unwrap(),
        r::top_level_comma(s).map_or(u32::MAX, |v| v as u32)
    );
}
fn colours() {
    let mut cases = vec![
        "none",
        "currentColor",
        "#ff0088",
        "light-dark(#112233, #ddeeff)",
        "url(#grad)",
        "-exact-platform-color(labelColor)",
        "oklch(0.7 0.2 140)",
        "url(#a) url(#b)",
        "url(#a) none",
        "url(#a) #ff0000",
        "URL( '#🦀' ) red",
        "url(#)",
        "url(#a) foo",
        "url(#a",
        "transparent",
        "  \u{3000}ReD\u{85}",
        "color(--xyz)",
        "COLOR(--a)",
        "color( --a 1 2 3)",
        "light-dark(rgb(20,3,5),hsl(140 0% 40%))",
        "light-dark(red,currentcolor)",
        "light-dark(bad,blue)",
        "rgb(1 2 3 / none)",
        "rgb(1,2,3,0.2)",
        "hsl(3turn 10 1)",
        "hwb(-34 0% 100%)",
        "color(display-p3 1 2 .3)",
        "rgba(0 0 0 / 3e400)",
        "hsl(1e222 5% 23%)",
        "x),a",
        "rgb(1,2%,3)",
        "rgb(1. 0 0)",
        "rgb(0 0 0/50%)",
        "hsl(1rad,20%,30%)",
        "",
        "lab(none 1 2)",
    ];
    cases.extend(r::COLOR_ROLES);
    cases.extend(include_str!("names.txt").lines());
    let mut seed = 910;
    for s in &cases {
        colour(s);
    }
    for _ in 0..2048 {
        let [a, b, c, d] = next(&mut seed).to_be_bytes();
        let name = ["hsl", "hwb", "rgb", "rgba", "lch", "oklab", "oklch", "x"][a as usize % 8];
        colour(&format!("{name}({b} {c}% {d}% / .{a})"));
    }
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| colour(&"url(#a)".repeat(50000)))
        .unwrap()
        .join()
        .unwrap();
    println!("{} paint, colour, srgb and comma cases", cases.len() + 2049);
}

fn matrix(m: k::SvgAffine) -> Option<[u32; 6]> {
    m.ok.then(|| [m.a, m.b, m.c, m.d, m.e, m.f].map(bits))
}
fn bits(v: f32) -> u32 {
    if v.is_nan() {
        f32::NAN.to_bits()
    } else {
        v.to_bits()
    }
}
fn boxes() {
    let mut cases: Vec<String> = [
        "0 0 24 24",
        "0 0 -10 10",
        "",
        "0 0 0 0",
        "1 2 3 4 5",
        "NaN 2 3 4",
        "-0,+0,1e-40,2",
        "1. 2 .3 4",
        ",,1,,2 3 4,,",
        "1 2 3 1e40",
        "1 2 3 4\u{a0}",
    ]
    .map(String::from)
    .to_vec();
    let mut seed = 42;
    for _ in 0..512 {
        let [a, b, c, d] = next(&mut seed).to_be_bytes();
        cases.push(format!("-{a} {b} {c}.2 {d}"));
    }
    for s in &cases {
        let v = k::svg_parse_view_box(s.as_bytes()).unwrap();
        let b = r::parse_view_box(s);
        assert_eq!(
            v.ok.then(|| [v.x, v.y, v.width, v.height].map(bits)),
            b.map(|m| [m.x, m.y, m.width, m.height].map(bits)),
            "{s}"
        );
        for word in [
            "",
            "none",
            "xMidYMid meet",
            "xMaxYMin slice",
            " xMinYMax\u{2003}slice",
            "xMaxxMidYMid meet",
            "xMidYMax slice extra",
        ] {
            let m = k::svg_view_box_transform(&v, word.as_bytes(), 48., 48.).unwrap();
            let a = r::view_box_transform(b, Some(word), 48., 48.);
            assert_eq!(matrix(m), a.map(|x| x.map(bits)), "{s} {word}");
            if let Some(a) = a {
                assert_eq!(k::svg_is_identity(&m).unwrap(), r::is_identity(a));
                assert_eq!(
                    matrix(k::svg_invert(&m).unwrap()),
                    r::invert(a).map(|x| x.map(bits))
                );
                let p = k::svg_apply(&m, 5., -6.).unwrap();
                let (x, y) = r::apply(a, (5., -6.));
                assert_eq!([p.x, p.y].map(bits), [x, y].map(bits));
            }
        }
    }
    println!("{} view boxes x 7 mappings", cases.len());
}

fn transform(s: &str) {
    use r::TransformFn::*;
    let mut dst = [0; 224];
    let n = k::svg_parse_transforms(s.as_bytes(), &mut dst).unwrap();
    let Some(list) = r::TransformList::parse(s) else {
        assert_eq!(n, u32::MAX, "{s}");
        return;
    };
    assert_eq!(n as usize, list.0.len(), "{s}");
    for (i, t) in list.0.iter().enumerate() {
        let (kind, vals) = match *t {
            Matrix(m) => (1, m.to_vec()),
            Translate(x, y) => (2, vec![x, y]),
            Scale(x, y) => (3, vec![x, y]),
            Rotate(a, b, c) => (4, vec![a, b, c]),
            Skew(a, b) => (5, vec![a, b]),
        };
        let row = &dst[7 * i..][..7];
        assert_eq!(row[0], kind, "{s}");
        for (u, v) in row[1..].iter().zip(vals) {
            assert_eq!(*u, bits(v), "{s}");
        }
        let [x, y, z, d, e, f] = <[u32; 6]>::try_from(&row[1..]).unwrap().map(f32::from_bits);
        let got = k::svg_function_matrix(&k::SvgTransform {
            kind,
            x,
            y,
            z,
            d,
            e,
            f,
        })
        .unwrap();
        assert_eq!(matrix(got).unwrap(), t.matrix().map(bits), "{s}");
    }
    assert_eq!(
        matrix(k::svg_matrix(&dst, n).unwrap()).unwrap(),
        list.matrix().map(bits),
        "{s}"
    );
    assert_eq!(k::svg_is_finite(&dst, n).unwrap(), list.is_finite(), "{s}");
    let mut buf = [0; 16384];
    let end = k::svg_css(&dst, n, &mut buf).unwrap() as usize;
    assert_eq!(std::str::from_utf8(&buf[..end]).unwrap(), list.css(), "{s}");
    assert_eq!(k::svg_css(&dst, n, &mut buf[..end - 1]).unwrap(), u32::MAX);
}
fn transforms() {
    let fixed = [
        "",
        "none",
        ",,,",
        "translate(4px, 2px) scale(2)",
        "translate(10%)",
        "translate(1px)",
        "translateX(5) translateY(-10px)",
        "scaleX(4) scaleY(5)",
        "skewX(90)skewY(-90)",
        "skew(22 46)",
        "scale(-0,0.5)",
        "rotate(45deg 10 -20)",
        "rotate(2rad)",
        "rotate(12grad)",
        "rotate(.25turn)",
        "rotate(3e38turn)",
        "rotate(0 1)",
        "rotate(90)",
        "matrix(1,2,3,4,5,6)",
        "scale(1e-45,3.4028235e38)",
        "translate(-0.2 0.1)",
        "scale(1 2 3)",
        "unknown()",
        "translate(2PX)",
        "rotate(1e40)",
        "scale(3e38) scale(5)",
        "skew(-0)",
    ];
    for s in fixed {
        transform(s);
    }
    for n in [32, 33] {
        transform(&"scale(2)".repeat(n));
    }
    let mut seed = 9277;
    for _ in 0..1024 {
        let d = f32::from_bits(next(&mut seed));
        transform(&format!("rotate({d}deg) skew({d}) translate({d}px)"));
        if d.is_finite() {
            assert_eq!(
                matrix(k::svg_rotate(d).unwrap()).unwrap(),
                r::rotate(d).map(bits),
                "{d}"
            );
        }
    }
    for s in [
        "1px", " 2px ", "-0", "3e-45px", "NaN", "1%", "1 px", "2PX", "3.4e39", "1.2e-40",
    ] {
        let x = k::svg_parse_length(s.as_bytes()).unwrap();
        assert_eq!(
            x.ok.then(|| bits(x.value)),
            r::transform::parse_length(s).map(bits)
        );
    }
    println!("{} transform lists and 10 lengths", fixed.len() + 1026);
}

mod rows;
fn paths() {
    let mut cases: Vec<String> = [
        "",
        "m1 2 3 4zZ l1 1",
        "M,0 1,, 2 3Z",
        "M1 1,",
        "M0 0 T1 1",
        "M0 0 A1 1 0 0 1 1 1",
        "M1 2 A1 1 0 1 1 1 2",
        "M5 5 L10 5 Z L x",
        "M3e38 0 Z l3e38 0",
        "M-3e38 0 Q3e38 0 0 0 T3e38 0",
        "M0 0 ZQ",
        "M0 0 L2.1e 3",
    ]
    .map(String::from)
    .to_vec();
    let mut seed = 7777;
    for _ in 0..256 {
        let [a, b, c, d] = next(&mut seed).to_be_bytes();
        cases.push(format!(
            "M{a} {b} l-{c} {d} h2 v-3 Q{a} {c} {b} {d} t4 8 z c1 2 3 4 5 6 s-{b} {a} {c} {d}"
        ));
        cases.push(format!("M{a} {b} A{c} {d} {b} {} {} {d} {c}", a % 2, d % 2));
        cases.push(format!(
            "m{a} {b}a{c} {d} {b} {} {} {d} {c} Zl3 2",
            d % 2,
            b % 2
        ));
    }
    for s in &cases {
        compare_path(s, true);
    }
    println!("{} path, geometry and marker cases", cases.len());
}

fn compare_path(s: &str, measure: bool) {
    let (p, ends) = r::parse_d_commands(s);
    let mut rows = [u32::MAX; 512];
    let mut cmds = [u32::MAX; 512];
    let k = k::svg_parse_d(s.as_bytes(), &mut rows, &mut cmds).unwrap();
    assert!(!k.full, "{s:?}");
    assert_eq!(k.whole, r::parse_d_whole(s).is_some(), "{s}");
    assert_eq!(k.commands as usize, ends.len(), "{s}");
    let used = k.segments as usize * 7;
    assert_eq!(&rows[..used], rows::segments(&p), "{s}");
    assert_eq!(rows[used], u32::MAX);
    for (i, e) in ends.iter().enumerate() {
        assert_eq!(cmds[i * 9 + 8], *e as u32, "{s}");
    }
    let authored = r::parse_d_authored(s);
    assert_eq!(authored.is_some(), k.whole, "{s:?}");
    if let Some(args) = authored {
        assert_eq!(args.len(), ends.len(), "{s:?}");
        for (i, a) in args.iter().enumerate() {
            assert_eq!(cmds[9 * i], a.verb as u32);
            assert_eq!(
                cmds[9 * i + 1..9 * i + 8],
                a.args.map(|v| bits(v as f32)),
                "{s}"
            );
        }
    }
    if !measure {
        return;
    }
    let b = k::svg_bounds(&rows, k.segments).unwrap();
    assert_eq!(
        b.ok.then(|| [b.x, b.y, b.width, b.height].map(bits)),
        p.bounds().map(|(x, y, w, h)| [x, y, w, h].map(bits)),
        "bounds {s}"
    );
    assert_eq!(
        k::svg_length(&rows, k.segments).unwrap().to_bits(),
        p.length().to_bits(),
        "length {s}"
    );
}

// One stream per grammar, with both successful and refused suffixes.
// Byte inputs that cannot be Rust &str are covered by the K boundary tests.
fn generated() {
    let mut seed = 0x53564733;
    let mut checked = 0;
    for i in 0..1_000_000 {
        let value = next(&mut seed);
        let [a, b, c, d] = value.to_be_bytes();
        let pick = |items: &[&'static str]| items[(value as usize >> 8) % items.len()];
        let sep = pick(&[" ", ",", "\n", "\t", ", ", "\x0b", "  ", ""]);
        let end = ["", "", "", "", "e", "\0", ",", " \n", "🦀", ".5"][d as usize % 10];
        let xy = format!("{a}{sep}-{b} +{c} {d}{end}");
        let points = r::parse_points(&xy);
        let mut dst = [0; 64];
        let n = k::svg_parse_points(xy.as_bytes(), &mut dst).unwrap();
        assert_eq!(n as usize, points.len(), "{xy:?}");
        for ((x, y), row) in points.iter().zip(dst.chunks_exact(2)) {
            assert_eq!(row, [bits(*x), bits(*y)], "{xy:?}");
        }
        let cmd = pick(&[
            "L", "l", "H", "h", "V", "v", "Q", "q", "T", "t", "C", "c", "S", "s", "M", "m", "Z",
            "z", "A", "a", "!", "",
        ]);
        let args = match cmd {
            "C" | "c" => format!("1 2 {xy}"),
            "A" | "a" => format!("{c} {d} {a} 01 {b} -{a}{end}"),
            _ => xy,
        };
        compare_path(&format!("M{a} {b}{cmd}{args}"), false);

        let unit = pick(&["px", "", "px", "PX", "e-2", "%", "e40"]);
        let len = format!("-{a}.{value}{unit}{end}");
        let x = k::svg_parse_length(len.as_bytes()).unwrap();
        assert_eq!(
            x.ok.then(|| bits(x.value)),
            r::transform::parse_length(&len).map(bits),
            "{len:?}"
        );
        let name = pick(&[
            "scale",
            "scaleX",
            "scaleY",
            "translate",
            "translateX",
            "translateY",
            "rotate",
            "skew",
            "skewX",
            "skewY",
            "matrix",
            "bad",
        ]);
        let args = match name {
            "matrix" => format!("{a} {b} {c} {d} 0 1"),
            "rotate" => format!(
                "{a}{} {b} {c}",
                ["deg", "rad", "turn", "grad"][d as usize % 4]
            ),
            "skew" | "translate" | "scale" => format!("{a}{sep}{b}"),
            _ => format!("-{a}.{b}"),
        };
        let mut list = format!("{name}({args}){sep}scale({c}.{d}){end}");
        if i % 4096 < 2 {
            list = format!("translate({value}){}", "scale(2)".repeat(31 + i % 2));
        }
        transform(&list);

        let text = format!("-{a}{sep}{b} {c} {d}{end}");
        let v = k::svg_parse_view_box(text.as_bytes()).unwrap();
        let want = r::parse_view_box(&text);
        assert_eq!(
            v.ok.then(|| [v.x, v.y, v.width, v.height].map(bits)),
            want.map(|b| [b.x, b.y, b.width, b.height].map(bits)),
            "{text:?}"
        );
        let mode = pick(&["none", "xMinYMax slice", "xMidYMid meet", "xMaxYMin", "bad"]);
        assert_eq!(
            matrix(k::svg_view_box_transform(&v, mode.as_bytes(), 48., 24.).unwrap()),
            r::view_box_transform(want, Some(mode), 48., 24.).map(|m| m.map(bits)),
            "{text:?} {mode}"
        );

        let hex = format!("#{value:08x}");
        compare_hex(&hex[..1 + a as usize % 9]);
        let rgb = format!("rgb({a}{sep}{b}{sep}{c})");
        colour(&match d % 7 {
            0 => format!("url(#{value}){end}"),
            1 => format!("light-dark({rgb},{hex})"),
            2 => format!("hsl({a} {b}% {c}% / .{d})"),
            3 => format!("url(#a) {hex}{end}"),
            4 => format!("light-dark({hex},light-dark(red,{rgb}))"),
            5 => hex,
            _ => rgb,
        });
        checked += 1;
    }
    println!(
        "{checked} generated cases per grammar (paths, points, lengths, transforms, view boxes, hex, paints)"
    );
}

use exact_core::style_ir::literal::*;

pub fn collect() {
    let mut cases: Vec<String> = [
        "",
        " ",
        "auto",
        "thin",
        "none",
        "normal",
        "start",
        "end",
        "center",
        "NONE",
        "NoNe",
        "None mandatory",
        " x",
        "Y\tmandatory",
        " Both Proximity ",
        "\rboth\x0cmandatorY\n",
        "both  y",
        "x x x",
        "start center end",
        "none none",
        "end bad",
        "unSet",
        "unset",
        "inherit",
        "initial",
        "\u{2003}initial\u{a0}",
        "\u{0085}\u{3000}",
        "\x0bstart",
        "x\x0bmandatory",
        "-",
        "+",
        ".",
        "+.",
        "1.2.3",
        "1.e-1",
        "1E",
        "1E+",
        "-0",
        "0e0",
        "-0.00e9223372036854775807",
        "0e9223372036854775808",
        "1e-9223372036854775808",
        "1e9223372036854775806",
        "0e-9223372036854775809",
        "1e4294967294",
        "1e-4294967298",
        "1e4294967305",
        "1e-4294967305",
        "1e7",
        "1e8",
        "1e9",
        "1e10",
        "1e-2",
        "1e-3",
        "1e-4",
        "1.00001",
        "-12.5",
        "+12.50",
        "1.20",
        "1.003e3",
        "0.1",
        ".01",
        "-.01",
        "1e-0",
        "10.001E+1",
        "002.0e02",
        "21474836.47",
        "21474836.48",
        "2147483647e-2",
        "21474836470e-3",
        "2147483648e-2",
        "214748364e-1",
        "214748365e-1",
        "2147483641e-2",
        "2147483651e-2",
        "21474836401e-3",
        "21474836501e-3",
        "1_0",
        "１２",
        "1 0",
        "1\0",
        "1e1e2",
        "0.0.0",
        "1.e.1",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    for a in ["none", "start", "end", "center", "bad", "X", "y", "both"] {
        for b in [
            "",
            "none",
            "start",
            "end",
            "center",
            "bad",
            "mandatory",
            "proximity",
        ] {
            cases.push(format!("\t{a}  {b}\r"));
        }
    }
    let mut seed = 0x9a12_u32;
    for _ in 0..192 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(format!(
            "{}.{:03}e{}",
            seed / 1000,
            seed % 1000,
            (seed % 18) as i32 - 9
        ));
    }
    let mut data = vec![];
    for s in cases {
        data.extend([s.len() as u8, clears(&s) as u8]);
        data.extend(basis_points(&s).unwrap_or(-1).to_le_bytes());
        for v in [
            scrollbar_width(&s),
            scroll_snap_type(&s),
            scroll_snap_align(&s),
        ] {
            data.extend(v.map(i32::from).unwrap_or(-1).to_le_bytes());
        }
        data.extend(s.as_bytes());
    }
    super::save("words", &data);
    data.clear();
    for i in 0..=255 {
        let (x, y, m) = scroll_snap_type_axes(i);
        data.extend([
            x as u8 + 2 * y as u8 + 4 * m as u8,
            scroll_snap_align_along(i, true),
            scroll_snap_align_along(i, false),
        ]);
    }
    super::save("snap", &data);
}

use exact_core::style_ir::{named, StylePropId as P, StyleValue as V};
fn unpack(value: Option<V>) -> (u8, u32, u32) {
    match value {
        None => (0, 0, 0),
        Some(V::Length(n)) => (1, n as u32, 0),
        Some(V::Percent(n)) => (2, n as u32, 0),
        Some(V::Auto) => (3, 0, 0),
        Some(V::Color(n)) => (4, n, 0),
        Some(V::Display(v)) => (5, v as u32, 0),
        Some(V::FlexDirection(v)) => (6, v as u32, 0),
        Some(V::Align(v)) => (7, v as u32, 0),
        Some(V::Direction(v)) => (8, v as u32, 0),
        Some(V::Keyword(n)) => (12, n.into(), 0),
        Some(V::Factor(n)) => (13, n, 0),
        Some(V::NamedFont(n)) => (14, n.into(), 0),
        Some(V::HeadingWeight) => (15, 0, 0),
        Some(V::Points(n)) => (17, n, 0),
        Some(V::ColorPair([a, b])) => (19, a, b),
        Some(V::Ratio([a, b])) => (23, a, b),
        Some(V::AutoRatio([a, b])) => (24, a, b),
        Some(V::Rem(n)) => (26, n, 0),
        Some(V::Hairline) => (32, 0, 0),
        Some(v) => panic!("unexpected {v:?}"),
    }
}

fn case(data: &mut Vec<u8>, p: u8, v: Literal, link: u8) {
    let names = match link {
        0 => None,
        4 => Some(named::BODY_READERS),
        5 => Some(named::NAMED_STYLES),
        6 => Some(named::LENGTHS_ONLY),
        7 => Some(named::WITH_LENGTHS),
        _ => unreachable!(),
    };
    let (kind, bits, s) = match v {
        Literal::Bool(b) => (0, b as u64, ""),
        Literal::Number(n) => (1, n.to_bits(), ""),
        Literal::Str(s) => (2, 0, s),
    };
    let got = value_in(P(p.into()), v, names);
    if link == 5 {
        assert_eq!(got, value(P(p.into()), v));
    }
    let (tag, a, b) = unpack(got);
    data.extend([p, kind, link, tag]);
    data.extend(a.to_le_bytes());
    data.extend(b.to_le_bytes());
    data.extend(bits.to_le_bytes());
    data.push(s.len().try_into().unwrap());
    data.extend(s.as_bytes());
}
pub fn values() {
    let mut data = vec![];
    for p in 0..=88 {
        for n in [-1., 0., 1.1] {
            case(&mut data, p, Literal::Number(n), 5);
        }
        for s in ["auto", "1.1px", "-1rem", "25%"] {
            case(&mut data, p, Literal::Str(s), 5);
        }
        case(&mut data, p, Literal::Bool(true), 5);
    }
    case(&mut data, 18, Literal::Bool(false), 5);
    for p in [1, 4, 13, 16, 19, 36, 47, 64, 67] {
        let factor = 1. / 1048576f64;
        for n in [
            -0.,
            -1.1,
            -2147483648. / 64.,
            -2147483647. / 64.,
            2147483647. / 64.,
            2147483648. / 64.,
            1.,
            1000.,
            1001.,
            factor.next_down(),
            factor,
            1048576.,
            1048576f64.next_up(),
            1.4,
            1e-300,
            f64::MAX,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ] {
            case(&mut data, p, Literal::Number(n), 5);
        }
    }
    for p in [1, 2, 4, 9, 10, 19, 36, 39, 48, 53, 64, 76, 80] {
        for s in [
            "-0px",
            "-.3px",
            "+0.0px",
            "0.1rem",
            "1e60rem",
            "1e40px",
            "-exact-hairline",
            "nanpx",
            "infinityrem",
            "two",
            "rem",
            "-0rem",
            "0%",
            "-3%",
            "1.005%",
            "-0em",
            "1.5em",
            "1e40em",
            "MIN-content",
            " Fit-Content ",
            "max-content",
        ] {
            case(&mut data, p, Literal::Str(s), 5);
        }
    }
    for link in [0, 4, 5, 6, 7] {
        for s in super::named::names() {
            case(&mut data, 4, Literal::Str(&s), link);
        }
    }
    for (p,words) in [
        (3,"#aabbcc|#001122ff|#fff|#ffffffff|#aa11g2|light-dark( #aA1122, #c0ffee00 )|light-dark(#ffff00,#bbbbbb)|light-dark(#ffff00,)|light-dark(,#123456)|light-dark(#ffffffff)|light-dark(#112233,#000000,#ffffff)|light-dark(#112233,#000000)|light-dark(#112233,#000000]|#fffffg|red"),
        (67,"1|auto|AUTO 1.4 / 1|1.5/2 auto|3 /2|auto auto|2 2|auto 1 auto|1/|1//2|/|1 / auto|1 / 1 / 2|2/3/|4/0|-1/2|1/-1|0.1/0.00000000000001|1e309|NaN|3.5e38|0|-0 / -0|1e-90/1e-90|1.1e15|1e30 / 1e36|1.0000000000000002"),
        (16,"0|1|1000|1001|65536|+500|-1|heavy|normal|bold|-exact-heading-title-weight"),
        (64,"1|0|.1|-0|-1|1.01|1e39|NaN|0.5x"),
        (56,"system-ui| ui-sans-serif |sans-serif|ui-serif|serif|ui-monospace|monospace|ui-rounded"),
        (65,"x mandatory|none|both"),(66,"end start|center"),(75,"thin|none"),
        (62,"line-through underline|underline line-through|line-through|underline|none"),
    ] {
        for s in words.split('|'){case(&mut data,p,Literal::Str(s),5);}
    }
    for p in [
        5, 6, 7, 8, 12, 14, 15, 17, 23, 26, 27, 40, 41, 42, 43, 44, 45, 46, 60, 61, 68, 69, 70, 71,
        84, 85, 86, 87,
    ] {
        for s in "none hidden solid inset dotted dashed auto left center right justify start end content-box border-box static relative absolute sticky block flex grid row column ltr rtl normal flex-start flex-end space-between space-around space-evenly stretch baseline visible scroll clip nowrap wrap wrap-reverse pre-wrap pre-line pre ellipsis fixed content break-word anywhere manual trim-start trim-end trim-both text cap ex text-alphabetic cap-alphabetic ex-alphabetic balance uppercase lowercase capitalize".split(' ') {
            if value(P(p.into()),Literal::Str(s)).is_some(){case(&mut data,p,Literal::Str(s),5);}
        }
    }
    super::save("values", &data);
    data.clear();
    for p in 0..=88 {
        for n in [-1f32, 0., 0.125, f32::NAN, f32::INFINITY] {
            let (tag, a, _) = unpack(fractional_points(P(p), n));
            data.extend([p as u8, tag]);
            data.extend(n.to_le_bytes());
            data.extend(a.to_le_bytes());
        }
    }
    super::save("fraction", &data);
}

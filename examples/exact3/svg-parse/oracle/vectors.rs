//! Build replay tests from the pinned Rust APIs alone.
use exact_svg_parse as r;
use std::fmt::Write;

fn bytes(data: &[u8]) -> String {
    let mut s = String::from("b\"");
    for &b in data {
        if (32..127).contains(&b) && !matches!(b, b'"' | b'\\') {
            s.push(b as char)
        } else {
            write!(s, "\\x{b:02x}").unwrap();
        }
    }
    s.push('"');
    s
}
fn words(v: &[u32]) -> String {
    bytes(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
mod rows;
use rows::{bits, segments};
fn path(s: &str, measure: bool) -> String {
    let (path, ends) = r::parse_d_commands(s);
    assert_eq!(path, r::parse_d(s));
    let whole = r::parse_d_whole(s).is_some();
    let mut commands = Vec::new();
    if let Some(items) = r::parse_d_authored(s) {
        for cmd in items {
            commands.push(cmd.verb as u32);
            commands.extend(cmd.args.map(|v| bits(v as f32)));
        }
    }
    let b = path
        .bounds()
        .map_or(vec![], |(x, y, w, h)| [x, y, w, h].map(bits).to_vec());
    let length = if measure {
        path.length().to_bits()
    } else {
        u64::MAX
    };
    let mapped = path.transformed(r::translate(3., -4.));
    format!(
        "path(s: {},segs: {},ends: {},args: {},whole: {whole},bounds: {},length: {length},mapped: {})",
        bytes(s.as_bytes()),
        words(&segments(&path)),
        words(&ends.iter().map(|&e| e as u32).collect::<Vec<_>>()),
        words(&commands),
        words(&b),
        words(&segments(&mapped))
    )
}
fn points(s: &str) -> String {
    let pts = r::parse_points(s);
    let xy = pts
        .iter()
        .flat_map(|&(x, y)| [bits(x), bits(y)])
        .collect::<Vec<_>>();
    format!(
        "points(s: {},xy: {},poly: {})",
        bytes(s.as_bytes()),
        words(&xy),
        words(&segments(&r::Path::polyline(&pts, true)))
    )
}
fn paint(s: &str) -> String {
    use r::{ParsedColor as C, SvgPaint as P};
    let mut data = vec![];
    let mut id = String::new();
    for p in [P::parse(s), r::parse_color_value(s).map(P::Color)] {
        data.extend(match p {
            None => [0, 0, 0],
            Some(P::Color(C::Fixed(a))) => [1, a, 0],
            Some(P::Color(C::LightDark(a, b))) => [2, a, b],
            Some(P::Color(C::Unsupported(why))) => [
                match why {
                    "role" => 3,
                    "platform" => 4,
                    "profiled" => 5,
                    "wide-gamut" => 6,
                    _ => panic!(),
                },
                0,
                0,
            ],
            Some(P::None) => [7, 0, 0],
            Some(P::CurrentColor) => [8, 0, 0],
            Some(P::Url(url)) => {
                id = url;
                [9, 0, 0]
            }
        });
    }
    let opt = |v: Option<u32>| v.map_or(0, |v| 1u64 << 32 | u64::from(v));
    format!(
        "paint(s: {},data: {},url: {},hex: {},srgb: {},comma: {})",
        bytes(s.as_bytes()),
        words(&data),
        bytes(id.as_bytes()),
        opt(r::parse_hex(s)),
        opt(r::parse_srgb(s)),
        r::top_level_comma(s).map_or(u32::MAX, |v| v as u32)
    )
}
fn transform(s: &str) -> String {
    use r::TransformFn::*;
    let list = r::TransformList::parse(s);
    let mut data = vec![];
    let mut css = String::new();
    let mut finite = false;
    if let Some(list) = &list {
        for f in &list.0 {
            let (kind, vals) = match *f {
                Matrix(m) => (1, m),
                Translate(x, y) => (2, [x, y, 0., 0., 0., 0.]),
                Scale(x, y) => (3, [x, y, 0., 0., 0., 0.]),
                Rotate(a, b, c) => (4, [a, b, c, 0., 0., 0.]),
                Skew(a, b) => (5, [a, b, 0., 0., 0., 0.]),
            };
            data.push(kind);
            data.extend(vals.map(bits));
        }
        data.extend(list.matrix().map(bits));
        css = list.css();
        finite = list.is_finite();
    }
    format!(
        "transforms(s: {},data: {},css: {},finite: {})",
        bytes(s.as_bytes()),
        words(&data),
        bytes(css.as_bytes()),
        finite
    )
}
fn view(s: &str, preserve: &str) -> String {
    let b = r::parse_view_box(s);
    let mut data = b.map_or(vec![], |b| [b.x, b.y, b.width, b.height].map(bits).to_vec());
    let m = r::view_box_transform(b, Some(preserve), 48., 48.);
    if let Some(m) = m {
        data.extend(m.map(bits));
        if let Some(inv) = r::invert(m) {
            data.extend(inv.map(bits));
        }
    }
    format!(
        "box(s: {},preserve: {},ok: {},identity: {},data: {})",
        bytes(s.as_bytes()),
        bytes(preserve.as_bytes()),
        b.is_some(),
        m.is_some_and(r::is_identity),
        words(&data)
    )
}

fn schema() {
    let source = include_bytes!(concat!(env!("R"), "/kernel/tables/schema.json"));
    let rust = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut expected = String::new();
    for (name, prefix) in [
        ("NodeType", "NODE"),
        ("PropId", "PROP"),
        ("StyleId", "STYLE"),
    ] {
        let body = rust
            .split_once(&format!("pub enum {name} {{"))
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0;
        let mut table = vec![];
        for row in body.lines().filter(|x| x.contains(" = ")) {
            let (variant, value) = row.trim().trim_end_matches(',').split_once(" = ").unwrap();
            writeln!(expected, "const SVG_{prefix}_{variant}: u32={value}").unwrap();
            let id = value.parse::<usize>().unwrap();
            if id >= table.len() {
                table.resize(id + 1, b'0');
            }
            table[id] = b'1';
        }
        writeln!(expected, "const SVG_{prefix}S: Slice[u8]={}", bytes(&table)).unwrap();
    }
    writeln!(
        expected,
        "const SVG_ROLES: Slice[u8]={}",
        bytes((r::COLOR_ROLES.join("|") + "|").as_bytes())
    )
    .unwrap();
    let file = format!(
        "@export_abi\nfn test_svg_schema() -> bool:\n\tvar dst: FixedArray[u8,32768]=fixed_new()\n\tlet n=svg_generate(s: {},edit dst: dst.as_mut_slice())\n\tlet want={}\n\treturn n==want.len and svg_equal(s: dst.as_slice(),i: 0,word: want)\n",
        bytes(source),
        bytes(expected.as_bytes())
    );
    std::fs::write(concat!(env!("D"), "/schema_vector.lsrk"), file).unwrap();
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--audit-arcs") {
        for (i, text) in include_str!("arcs.txt").lines().enumerate() {
            let case = path(text, false);
            println!("@export_abi\nfn test_svg_arc_{i}() -> bool:\n\treturn svg_replay_{case}\n");
        }
        return;
    }
    schema();
    let unit = include_str!(concat!(env!("R"), "/svg-parse/src/lib.rs"))
        .split_once("#[cfg(test)]")
        .unwrap()
        .1;
    let integration = include_str!(concat!(
        env!("R"),
        "/svg-parse/tests/path_bounds_and_paint.rs"
    ));
    let mut cases = Vec::new();
    let mut harvested = 0;
    for file in [unit, integration] {
        for s in file.split('"').skip(1).step_by(2) {
            let v = match s {
                "grad" | "a" | "valid path" | "valid transform" | "valid viewBox" | "role"
                | "platform" | "wide-gamut" | "xMidYMid meet" => continue,
                "url(#a)" => {
                    assert!(integration.contains(".repeat(50_000)"));
                    let repeated = s.repeat(50_000);
                    assert!(r::SvgPaint::parse(&repeated).is_none());
                    format!("long(s: {},kind: 0)", bytes(repeated.as_bytes()))
                }
                "0,0 10,5 20,0" => points(s),
                s if s.starts_with('M') => path(s, false),
                s if s.starts_with("translate") => transform(s),
                s if s.starts_with("0 0 ") => view(s, "xMidYMid meet"),
                s if s.contains('{') => continue,
                _ => paint(s),
            };
            cases.push(v);
            harvested += 1;
        }
    }
    assert_eq!(harvested, 35);
    for text in include_str!("arcs.txt").lines() {
        cases.push(path(text, false));
    }
    for degrees in [0x7ec5af4f, 0xfec5af4f] {
        let matrix = r::rotate(f32::from_bits(degrees));
        cases.push(format!(
            "rotation(degrees: {degrees},data: {})",
            words(&matrix.map(bits))
        ));
    }
    for text in [
        "M0 0 l1 1E2",
        "M1 1 Q 2 2 3 3 Z T 4 4",
        "M0 0 Q1 1 2 2 S4 4 5 5",
        "M0 0 C1 1 2 2 3 3 T5 5",
    ] {
        cases.push(path(text, true));
    }
    for c in ['\u{b}', '\u{85}'] {
        cases.push(transform(&format!("scale(2){c}")));
    }
    let mapped_point = |matrix: [f32; 6]| {
        let point = r::Path(vec![r::Seg::Move(1.2, 0.1)]);
        format!(
            "mapped(segs: {},input: {},data: {})",
            words(&segments(&point)),
            words(&matrix.map(bits)),
            words(&segments(&point.transformed(matrix)))
        )
    };
    cases.push(mapped_point([
        398.875, 68.75, 387.875, -467.875, -290.625, 289.5,
    ]));
    for (x, y, u, v) in [
        (f32::NAN, 0., 1., 1.),
        (0., f32::NAN, 1., 1.),
        (1., 1., f32::NAN, f32::NAN),
        (0., 0., -0., -0.),
        (-0., -0., 0., 0.),
    ] {
        let p = r::Path(vec![r::Seg::Move(x, y), r::Seg::Line(u, v)]);
        let (a, b, w, h) = p.bounds().unwrap();
        cases.push(format!(
            "bounds(segs: {},data: {})",
            words(&segments(&p)),
            words(&[a, b, w, h].map(bits))
        ));
    }
    for (width, height) in [
        (-0., 0.),
        (0., -0.),
        (-f32::from_bits(1), 0.),
        (f32::NAN, 24.),
    ] {
        for preserve in [None, Some("xMidYMid slice"), Some("none")] {
            let m = r::view_box_transform(r::parse_view_box("0 0 24 24"), preserve, width, height)
                .unwrap();
            cases.push(format!(
                "viewport(preserve: {},width: {},height: {},data: {})",
                bytes(preserve.unwrap_or("").as_bytes()),
                bits(width),
                bits(height),
                words(&m.map(bits))
            ));
        }
    }
    for m in [
        [1e-12, 1.3e-16, -3., 3., 1e20, 255.],
        [1e-12, 0., 0., 1., 0., 0.],
        [-1e-12, 0., 0., 1., 0., 0.],
        [9e-13, 0., 0., 1., 0., 0.],
    ] {
        let expected = r::invert(m)
            .map(|a| a.map(bits).to_vec())
            .unwrap_or_default();
        cases.push(format!(
            "inverse(input: {},data: {})",
            words(&m.map(bits)),
            words(&expected)
        ));
    }
    cases.push(points("1 2 3 4 5 6e"));
    cases.push(path("M0 0 C100000 0 -100000 0 0 0", true));
    cases.push(path("M0 3e38 v3e38", false));
    cases.push(transform("scale(\u{a0}2\u{a0})"));
    cases.push(transform("\u{a0}none\u{3000}"));
    cases.push(paint("url('#id')"));
    cases.push(path("M1 0 A1 1 0 1 1 0.5 -0.8660254", false));
    cases.push(transform(&"scale(2)".repeat(32)));
    for s in ["1px", " 2px ", "1%", "-0", "1.25e-4", "1e400"] {
        let v = r::transform::parse_length(s);
        cases.push(format!(
            "scalar(s: {},valid: {},value: {},packed: {})",
            bytes(s.as_bytes()),
            v.is_some(),
            v.map_or(0, bits),
            r::color::pack_rgba(12, 34, 56, 78)
        ));
    }
    cases.push(path("M0 0 C0 3 2 -3 2 0", true));
    let mut ids = vec![];
    for (n, p, b) in [
        (
            r::NodeType::Svg as u8,
            r::PropId::D as u16,
            r::StyleId::Fill as u32,
        ),
        (255, u16::MAX, u32::MAX),
        (r::NodeType::SvgPath as u8, 18, 0),
    ] {
        let t = r::NodeType::from_wire(n);
        ids.push(format!(
            "ids(n: {n},p: {p},b: {b},node: {},prop: {},style: {},element: {},tag: {})",
            t.map_or(u32::MAX, |v| v as u32),
            r::PropId::from_wire(p).map_or(u32::MAX, |v| v as u32),
            r::StyleId::from_bit(b).map_or(u32::MAX, |v| v as u32),
            t.is_some_and(|t| t.is_svg_element()),
            bytes(t.and_then(|t| t.svg_tag()).unwrap_or("").as_bytes())
        ));
    }
    cases.extend(ids);
    for s in [
        "",
        "L0 0",
        "M0 0,",
        "m2 3 4 5zZ h2v-3",
        "M0 0 A1 1 0 011 1",
        "M2 3 A0 9 0 0 1 5 6",
        "M2 3 A1 2 0 0 1 2 3",
        "M0 0Q1 2 2 4T4 8",
        "M1 1 C2 2 3 3 4 4 s1 1 2 2",
        "M0 0 C0 1 1 1 1 0",
        "M0 0 1e-4.3",
        "M0 0 Z 3 4",
    ] {
        cases.push(path(s, !s.contains('A')));
    }
    for s in ["", "1 2 3", "-1.5+.2,3e-4,9x", "1e400 0"] {
        cases.push(points(s));
    }
    for s in [
        "#abc",
        "#aB03",
        "transparent",
        "red",
        "rgb(1 2 3 / 50%)",
        "hsl(90 70% 20%)",
        "hwb(180 20% 30%)",
        "color(--name)",
        "light-dark(rgb(2,3,4),blue)",
        "url('#id') bad",
        "url(#a) currentColor",
        "x),y",
        "rgb(1,2%,3)",
        "light-dark(red,oklch(1 0 0))",
    ] {
        cases.push(paint(s));
    }
    for s in [
        "none",
        "matrix(1,2,3,4,5,6)",
        "rotate(45 2 1)",
        "skewX(90)",
        "skew(22 46)",
        "translateX(1px) scaleY(-0)",
        "rotate(1rad)",
        "scale(0.1)",
        "rotate(2 3)",
        "translate(1%)",
    ] {
        cases.push(transform(s));
    }
    cases.push(transform(&"scale(2)".repeat(33)));
    for s in [
        "1 1 0 0",
        "1 2 3 4",
        "-0,+0,1e-40,2",
        "1. 2 .3 4",
        "1 2 3 4 5",
        "NaN 2 3 4",
    ] {
        cases.push(view(s, "xMaxYMid slice"));
    }
    for (s, align) in [
        ("0 0 48 48", "none"),
        ("1 0 48 48", "none"),
        ("0 1 48 48", "none"),
        ("0 0 24 48", "none"),
        ("0 0 48 24", "none"),
        ("0 0 24 48", "xMidYMax\u{a0}slice"),
        ("0 0 24 48", "xMidYMax meet"),
        ("0 0 24 48", "xMidYMax other"),
        ("0 0 24 48", "xMidYMax sliced"),
        ("0 0 24 48", "xMaxYMin meet"),
        ("0 0 24 48", "xMidYMin meet"),
        ("0 0 48 24", "xMinYMid meet"),
        ("0 0 48 24", "xMinYMax meet"),
        ("1 3 24 48", ""),
        ("0 0 12 0", "none"),
        ("0 0 0 1", "none"),
        ("-4 -5 -1 1", "none"),
        ("-4 -5 1 -1", "none"),
        ("0 0 1 2,", "none"),
        ("1 2 3", "none"),
        ("1 2 0 1 3", "none"),
        ("1 2 3 4", "noneX"),
    ] {
        cases.push(view(s, align));
    }
    for s in [
        "translate(1)",
        "translateY(2px)",
        "scaleX(-3)",
        "scale(1 0.25)",
        "skew(3deg)",
        "skewY(2turn)",
        "skew(0 1rad)",
        "skewX(3grad)",
        "rotate(37 0 1)",
        "rotate(37 1 0)",
        "rotate(0.25turn)",
        "rotate(3e38turn)",
        "translate(3e38 0) translate(3e38 0)",
        "matrix(1 2 3 4 5)",
        "matrix(1 2 3 4 5 6 7)",
        "matrix(1)",
        "translateY(2 3)",
        "scale(1 2 3)",
        "rotate()",
        "scale(2px)",
        "unknown(1)",
        "skew(1",
        "scale",
        "scale(1),",
        "translate(1)junk",
        "rotate(deg)",
        "rotate(grad)",
        "rotate(rad)",
        "rotate(turn)",
        "scale(\t1\r\n,\u{c}2)",
        "",
        "rotate(1.3138408e38)",
    ] {
        cases.push(transform(s));
    }
    for s in [
        "M0 0A0 2 0 0 1 0 2",
        "M0 0A2 0 0 0 1 2 0",
        "M1 0A1 200000000 0 0 1 -1 0",
        "M1 0A.5 8388609 0 0 1 -1 0",
        "M1 0A.5 8388610 0 0 1 -1 0",
        "M0 0A1e10 1e10 0 0 1 1 0",
        "M1 2a10 20 30 0 1 7 8",
        "M-1 1A9 0 0 1 0 -1 9",
        "M0 0A1 1 0 2 1 1 1",
        "M0 0A1 1 0 0 2 1 1",
        "M1 0A1 1 0 1 0 0 1",
        "M1 0A1 1 0 0 1 0 1",
        "M1 0A1 1 0 0 1 -1 0",
        "M1 0A1 1 0 1 1 0 -1",
        "M0 0A1 1 0 0 0 0 2",
        "M2 3A-4 -4 0 0 0 5 6",
        "M2 1Z a2 2 0 011 1",
        "M0 0z a2 2 0 010 0",
        "M.5.5L+.9-.5",
        "M1. 2.0 3. 4.",
        "M1 2E+1L. 2",
        "M9 2L",
        "M1 2 l0,1E-2",
        "M1 1B2 2",
        "M0 0q1 2 3 4 t1 2 t1 1",
        "M5 6 7 8 9 10",
        "M1 1 C0 0 0 0 1 1",
        "M2 5C1 1 0 0 2 1",
        "M0 0C1 2 2 3 3 0",
        "M0 0C2 2 2 2 0 0",
        "M1 2L3 1H6V1Z",
        "M1 2,,,,3 4",
        "M1 2,,,+3 +4",
        "M1 2z3 4",
        "M1 2 @",
        "M1 2 .",
        "M3.4028235e38 0",
        "M3.4028236e38 0",
    ] {
        cases.push(path(s, !s.contains(['a', 'A'])));
    }
    for s in [
        "#FFF",
        "#09Af",
        "#Fa9050",
        "#ffaa00ff",
        "#ff",
        "#abcde",
        "#1234567",
        "#123456789",
        "ffff",
        "#ggg",
        "#@@@",
        "#/ff",
        "#:ff",
        "#`ff",
        "url()",
        "url(#)",
        "url(#x)",
        "url('')",
        "url(\"#x\")",
        "url(x)",
        "url(#x",
        "url(#x) none",
        "URL(  #x  )",
        "url(#x) url(#y)",
        "light-dark()",
        "light-dark(red)",
        "light-dark(,red)",
        "light-dark(red,invalid)",
        "light-dark(oklch(1 0 0),red)",
        "light-dark(red,blue)",
        "-exact-platform-color()",
        "color(--)",
        "(a,b),c",
        "currentColor",
        "NONE",
        "",
        " #fff ",
    ] {
        cases.push(paint(s));
    }
    for c in [
        '\u{9}', '\n', '\u{c}', '\r', '\u{1680}', '\u{2000}', '\u{200a}', '\u{2028}', '\u{2029}',
        '\u{202f}', '\u{205f}', '\u{3000}', '\u{200b}', '\u{feff}', '\u{180e}',
    ] {
        cases.push(transform(&format!("{c}scale(2){c}")));
    }
    for n in 0..=u8::MAX {
        if let Some(t) = r::NodeType::from_wire(n) {
            if let Some(tag) = t.svg_tag() {
                cases.push(format!(
                    "ids(n: {n},p: 0,b: 0,node: {n},prop: {},style: {},element: {},tag: {})",
                    r::PropId::from_wire(0).map_or(u32::MAX, |v| v as u32),
                    r::StyleId::from_bit(0).map_or(u32::MAX, |v| v as u32),
                    t.is_svg_element(),
                    bytes(tag.as_bytes())
                ));
            }
        }
    }
    let mut seed = 0x535647u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let [a, b, c, d] = seed.to_le_bytes();
        cases.push(path(&format!("M{a} {b} l{c} {d} h-{a} V{b} z"), true));
        cases.push(paint(&format!("rgba({a},{b},{c},.{d})")));
        cases.push(transform(&format!("translate({a}px {b}) scale({c})")));
        cases.push(view(&format!("{a} {b} {c} {d}"), "none"));
    }
    // Round 3. The two mapped points isolate the addition order on each axis.
    cases.push(path("M 0 0 A 1e18 1e18 0 0 0 1 0", true));
    cases.push(path("M0 0 +10 +20", true));
    cases.push(mapped_point([
        68.75, 398.875, -467.875, 387.875, 289.5, -290.625,
    ]));
    cases.push(transform("skew(0)"));
    eprintln!(
        "{} vectors, {} harvested text inputs plus ID probes",
        cases.len(),
        harvested
    );
    for (i, c) in cases.iter().enumerate() {
        println!("@export_abi\nfn test_svg_vector_{i}() -> bool:\n\treturn svg_replay_{c}\n");
    }
}

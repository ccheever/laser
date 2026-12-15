use exact_static_web::sanitize::*;
use std::collections::BTreeSet;

mod active {
    pub mod events {
        include!(env!("REPLACE_RS"));
    }
}
include!(env!("WRAP_RS"));

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn decode(h: &str) -> String {
    String::from_utf8(
        (0..h.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
            .collect(),
    )
    .unwrap()
}

fn dynamic(result: Result<String, DynamicSanitizeRefusal>) -> (i64, String) {
    match result {
        Ok(s) => (0, s),
        Err(tag) => (-4 - tag as i64, String::new()),
    }
}

fn answer(row: &str) -> (i64, String) {
    let v: Vec<_> = row.split('\t').collect();
    assert_eq!(v.len(), 6);
    let num: u32 = v[1].parse().unwrap();
    let (a, b, c) = (&decode(v[2]), &decode(v[3]), &decode(v[4]));
    let schemes: Vec<_> = v[5].split_terminator(':').map(decode).collect();
    let custom = &schemes.iter().map(String::as_str).collect::<Vec<_>>();
    let sink = || {
        [
            UrlSink::Href,
            UrlSink::ImageSrc,
            UrlSink::MediaSrc,
            UrlSink::SvgHref,
        ][num as usize]
    };
    let s = match v[0] {
        "escape_inline_script" => escape_inline_script(a),
        "escape_inline_style" => escape_inline_style(a),
        "image_runtime_js" => image_runtime_js(),
        "media_runtime_js" => media_runtime_js(),
        "href_runtime_js" => href_runtime_js(custom),
        "route_href_runtime_js" => route_href_runtime_js(custom),
        "fragment_href_runtime_js" => fragment_href_runtime_js(custom),
        "wrap_fragment_href" => match wrap_fragment_href(a) {
            Ok(s) => s,
            Err(e) => return (-10, e),
        },
        "admit_dynamic_svg_tag" => {
            return dynamic(admit_dynamic_svg_tag(a, num as usize).map(|_| String::new()))
        }
        "namespace_svg_def_id" => return dynamic(namespace_svg_def_id(num, a)),
        "svg_local_ref" => return dynamic(svg_local_ref(num, a)),
        "admit_dynamic_svg_attr" => {
            return dynamic(admit_dynamic_svg_attr(a, b).map(|_| String::new()))
        }
        "admit_dynamic_css_value" => {
            return dynamic(admit_dynamic_css_value(a).map(|_| String::new()))
        }
        "admit_mathml_tag_and_attr" => {
            return dynamic(
                admit_mathml_tag_and_attr(a, (num == 1).then_some((b, c))).map(|_| String::new()),
            )
        }
        "admit_url_scheme" => {
            return match admit_url_scheme(a, sink(), custom) {
                Ok(()) => (0, String::new()),
                Err(UrlRefusal::ForbiddenScheme(s)) => (1, s.into()),
                Err(UrlRefusal::DisallowedDataUrl) => (2, String::new()),
                Err(UrlRefusal::SchemeRelative) => (3, String::new()),
                Err(UrlRefusal::UndeclaredScheme(s)) => (4, s),
                Err(UrlRefusal::ControlCharacter) => (5, String::new()),
            }
        }
        "allowed_schemes" => allowed_schemes(sink(), custom).join(","),
        "allowed_schemes_pattern" => allowed_schemes_pattern(sink(), custom),
        "runtime_safe_href_js" => runtime_safe_href_js(custom),
        "raster_pattern" => RASTER_DATA_IMAGE_PATTERN.into(),
        "sanitize_table" => [
            DYNAMIC_SVG_CORE_TAGS,
            DYNAMIC_SVG_LOCAL_DEFS_TAGS,
            MATHML_CORE_TAGS,
        ][num as usize]
            .join(","),
        op => panic!("{op}"),
    };
    (0, s)
}

fn main() {
    let mut cases: BTreeSet<String> = include_str!("inputs.tsv")
        .lines()
        .map(str::to_owned)
        .collect();
    let mut add = |op: &str, n: u32, a: &str, b: &str, c: &str, custom: &[&str]| {
        let list = custom
            .iter()
            .map(|s| format!("{}:", hex(s)))
            .collect::<String>();
        cases.insert(format!(
            "{op}\t{n}\t{}\t{}\t{}\t{list}",
            hex(a),
            hex(b),
            hex(c)
        ));
    };
    for s in [
        "",
        "<",
        ">",
        "->",
        "-->",
        "--->",
        "a-->b<!--",
        "é",
        "\u{2028}",
        "\u{2029}",
        "\u{202a}",
        "\u{2000}",
        "</style",
        "</STYLeX",
        "</styl",
        "<!!",
        "<!--",
        "<!-",
        "</style<!--",
        "😀<é-->",
        "</styℓe",
        "</style>div > p",
        "<<!--",
        "é</STYLe\0",
    ] {
        add("escape_inline_script", 0, s, "", "", &[]);
        add("escape_inline_style", 0, s, "", "", &[]);
    }
    for op in ["image_runtime_js", "media_runtime_js", "raster_pattern"] {
        add(op, 0, "", "", "", &[]);
    }
    for schemes in [
        &[][..],
        &[""],
        &[
            "A",
            "a",
            "http",
            "tel",
            "z-9",
            "D.a+B",
            "bad*",
            "Ψ",
            "DATA",
            "JavaScript",
            "vbscript",
        ],
    ] {
        for op in [
            "href_runtime_js",
            "route_href_runtime_js",
            "fragment_href_runtime_js",
            "runtime_safe_href_js",
        ] {
            add(op, 0, "", "", "", schemes);
        }
        for sink in 0..4 {
            for op in ["allowed_schemes", "allowed_schemes_pattern"] {
                add(op, sink, "", "", "", schemes);
            }
            for s in [
                "",
                ":",
                "//",
                "\\/",
                "/",
                "?a:b",
                "#x:y",
                "MAilTo:",
                "x:",
                "A:",
                "javascript:",
                "VBSCRIPT:",
                "\u{9f}",
                "\u{a0}",
                "data:image/gif;base64,",
                "data:",
            ] {
                add("admit_url_scheme", sink, s, "", "", schemes);
            }
        }
    }
    for s in [
        "",
        "function routeHref",
        "function routeHref(",
        "éfunction routeHref(r){}",
        "function routeHref(function routeHref(",
    ] {
        add("wrap_fragment_href", 0, s, "", "", &[]);
    }
    for i in 0..3 {
        add("sanitize_table", i, "", "", "", &[]);
    }
    for tag in DYNAMIC_SVG_CORE_TAGS
        .iter()
        .chain(DYNAMIC_SVG_LOCAL_DEFS_TAGS)
        .chain(&[
            "",
            "SVG",
            "sv",
            "svgg",
            "svx",
            "circlx",
            "a,g",
            "lineargradient",
            "g,",
            "tspanX",
        ])
    {
        for depth in [0, 1, u32::MAX] {
            add("admit_dynamic_svg_tag", depth, tag, "", "", &[]);
        }
    }
    for s in [
        "",
        "A",
        "Z",
        "a",
        "z",
        "0",
        "9",
        "/",
        "@",
        ":",
        "[",
        "`",
        "{",
        "_",
        "-",
        ".",
        "é",
        "\0",
        &"x".repeat(63),
        &"y".repeat(64),
        &"z".repeat(65),
    ] {
        for id in [0, 9, 10, u32::MAX] {
            for op in ["namespace_svg_def_id", "svg_local_ref"] {
                add(op, id, s, "", "", &[]);
            }
        }
        add(
            "admit_dynamic_svg_attr",
            0,
            "fill",
            &format!("url(#{s})"),
            "",
            &[],
        );
    }
    for s in [
        "",
        "o",
        "oN",
        "onA",
        "Onclick",
        "xon",
        "HREF",
        "xlink:Href",
        "data-SYMBOL",
        "style",
        "filter",
        "mask",
        "SRC",
        "srcx",
        "é",
        "ß",
        "fill",
        "X",
    ] {
        add("admit_dynamic_svg_attr", 0, s, "a", "", &[]);
        add("admit_dynamic_svg_attr", 0, s, "\\", "", &[]);
    }
    for s in [
        "",
        " ",
        "uRl(",
        "url()",
        "url(#)",
        "url(#a)",
        "url(#a",
        "url(#a)x",
        "url(#💧)",
        "URL(#x)",
        "url( #a)",
        "url(#a) url(#a)",
        "\u{3000}url(#a)\u{a0}",
        "\u{200b}url(#x)",
        "url(#x)\n",
        "url(#x)\u{9f}",
        "u r L (x)",
        "aaaa",
        "Xj A vasCrIPT :",
        "Data :",
        "IMAGE - SET (",
        "@ import",
        "Express ion (",
        "/ *",
        "\\",
        ";",
        "{",
        "}",
        "<",
        ">",
        "\u{1f}",
        "~",
        "\u{7f}",
        "\u{80}",
        "\u{a0}",
        "\u{100}",
        "\u{9f}",
        "\t",
        "u\u{a0}rl(",
        "urrl(",
        "url",
        "urlx",
        "data",
        "expression",
        "javascript",
        "@impor",
        "image-set",
        "/",
        &"x".repeat(255),
        &"x".repeat(256),
        &"x".repeat(257),
        &"é".repeat(128),
        &"é".repeat(129),
    ] {
        add("admit_dynamic_css_value", 0, s, "", "", &[]);
        add("admit_dynamic_svg_attr", 0, "fill", s, "", &[]);
    }
    for tag in MATHML_CORE_TAGS
        .iter()
        .chain(&["mathx", "matx", "", "MATH", "x", "m", "mi,mn"])
    {
        add("admit_mathml_tag_and_attr", 0, tag, "", "", &[]);
        add("admit_mathml_tag_and_attr", 1, tag, "display", ";", &[]);
        add("admit_mathml_tag_and_attr", 1, tag, "bad", ";", &[]);
    }
    let names: &[&str] = include!(env!("MATH_ATTRS"));
    for name in names
        .iter()
        .chain(&["", "Display", "displax", "displayx", "dir,", "frame,accent"])
    {
        add("admit_mathml_tag_and_attr", 1, "math", name, "block", &[]);
    }
    let mut seed = 1191u32;
    let parts = [
        "x", "\n", "-->", "</Style", "<", "<!--", "\u{2028}", "\u{2029}", "🎵", "url(", "#id",
        "data :", ")", "\\", "!",
    ];
    for _ in 0..24 {
        let mut s = String::new();
        for _ in 0..6 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(parts[seed as usize % parts.len()]);
        }
        for op in [
            "escape_inline_script",
            "escape_inline_style",
            "admit_dynamic_css_value",
        ] {
            add(op, 0, &s, "", "", &[]);
        }
    }
    for row in cases {
        let (status, result) = answer(&row);
        println!("{row}\t{status}\t{}", hex(&result));
    }
}

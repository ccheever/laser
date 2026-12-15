// Differential testing includes the real Rust type conversions in the adapter.
use exact_static_web::sanitize as rust;
use web_sanitize_k::k;
mod adapter;
#[allow(dead_code)]
mod text {
    include!(env!("TEXT_BINDINGS"));
}

// Compare the two shared Unicode classifications used by the sanitizer
// against the running Rust toolchain, including the supplementary planes.
fn check_unicode() -> usize {
    let mut checked = 0;
    for ch in char::MIN..=char::MAX {
        let cp = ch as u32;
        assert_eq!(text::base_control(cp).unwrap(), ch.is_control(), "control U+{cp:04X}");
        assert_eq!(text::base_whitespace(cp).unwrap(), ch.is_whitespace(), "whitespace U+{cp:04X}");
        checked += 1;
    }
    checked
}
mod active {
    pub mod events {
        include!(env!("REPLACE_RS"));
    }
}
include!(env!("WRAP_RS"));

struct Samples(u64);
impl Samples {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as u32
    }
    fn pick<'a>(&mut self, values: &[&'a str]) -> &'a str {
        values[self.next() as usize % values.len()]
    }

    fn text(&mut self) -> String {
        let mut s = String::new();
        for _ in 0..self.next() % 7 {
            match self.next() % 12 {
                0 => s.push(char::from_u32(self.next() % 0x110000).unwrap_or('é')),
                1 => s.push((self.next() as u8).into()),
                2 => s.push_str(&"x".repeat([63, 64, 65, 255, 256, 257][self.next() as usize % 6])),
                _ => s.push_str(self.pick(&[
                    "<",
                    ">",
                    "-",
                    "--",
                    "-->",
                    "<!--",
                    "</style",
                    "</STYLe",
                    "</sty",
                    "le",
                    "</script>",
                    "\u{2028}",
                    "\u{2029}",
                    "url(",
                    "#",
                    "url(#a)",
                    "URL(#x)",
                    "data:",
                    "jAVascript:",
                    "image-SET(",
                    "@import",
                    "expression(",
                    "/*",
                    "\\",
                    ";",
                    "}",
                    "{",
                    " ",
                    "\t",
                    "\u{a0}",
                    "\u{85}",
                    "\u{2003}",
                    "\n",
                    "🎵",
                    "é",
                    "a3",
                    "-",
                    ":",
                    "x+Y",
                    "vbscript",
                    "function routeHref(",
                    "\0",
                    "on",
                    "style",
                    "href",
                    "/",
                    "?",
                    "tel:",
                    "https:",
                    "data:image/gif;base64,",
                ])),
            }
        }
        s
    }
}

fn invalid(i: u32, rng: &mut Samples) {
    let bad: &[u8] = match i % 7 {
        0 => b"\x80",
        1 => b"\xc0\xbf",
        2 => b"\xed\xa0\x80",
        3 => b"\xf4\x90\x80\x80",
        4 => b"\xe2",
        5 => b"\xf0\x9f\x8e",
        _ => b"\xff",
    };
    let mut bytes = rng.text().into_bytes();
    bytes.extend_from_slice(bad);
    let s = &bytes;
    assert!(std::str::from_utf8(s).is_err());
    let d = &mut [0u8; 16];
    let ends = &[s.len() as u32];
    let results = [
        k::web_escape_inline_script(s, d),
        k::web_escape_inline_style(s, d),
        k::web_wrap_fragment_href(s, d),
        k::web_href_runtime_js(s, ends, d),
        k::web_route_href_runtime_js(s, ends, d),
        k::web_fragment_href_runtime_js(s, ends, d),
        k::web_admit_dynamic_svg_tag(s, i),
        k::web_namespace_svg_def_id(i, s, d),
        k::web_svg_local_ref(i, s, d),
        k::web_admit_dynamic_svg_attr(s, b""),
        k::web_admit_dynamic_svg_attr(b"fill", s),
        k::web_admit_dynamic_css_value(s),
        k::web_admit_mathml_tag_and_attr(b"mn", 1, b"dir", s),
    ];
    for (index, rc) in results.into_iter().enumerate() {
        assert_eq!(rc, Ok(-2), "index={index} input={s:?}");
    }
}

include!(env!("WIDE_RS"));

// Every K call fails while the poisoned bindings are set, so each adapter
// entry must panic: an entry that still answers did not ask K.
fn quietly<T>(f: impl FnOnce() -> T) -> std::thread::Result<T> {
    use web_sanitize_k::POISON;
    use std::sync::atomic::Ordering::Relaxed;
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    POISON.store(true, Relaxed);
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    POISON.store(false, Relaxed);
    std::panic::set_hook(hook);
    outcome
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("wide") {
        return wide();
    }
    use rust::UrlSink::*;
    let mut rng = Samples(0x1191_1210_1184);
    let total = std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    let mut bad = 0;
    let mut poisoned = 0;
    for i in 0..total {
        let text = rng.text();
        let s = text.as_str();
        let id = rng.next();
        let name = rng.pick(&[
            "href",
            "On",
            "StYlE",
            "mask",
            "filter",
            "display",
            "dir",
            "fill",
            "xlink:href",
            "",
            s,
        ]);
        let tag = rng.pick(&[
            "svg",
            "line",
            "ellipse",
            "defs",
            "linearGradient",
            "math",
            "mi",
            "mstyle",
            "mrow",
            "mtd",
            s,
        ]);
        let attr = (i % 4 != 0).then_some((name, s));
        let scheme = rng.pick(&[
            "mailto", "http", "tel", "data", "vbscript", "a+b", "A.B", "x-3", "U", "", s,
        ]);
        let custom = &[
            scheme,
            s,
            rng.pick(&["a+b", "X.y", "VBScript", "a", "aa", scheme]),
        ];
        let sink = [Href, ImageSrc, MediaSrc, SvgHref][i as usize % 4];
        macro_rules! same {
            ($f:ident($($x:expr),*)) => {
                assert_eq!(adapter::$f($($x),*),rust::$f($($x),*),
                    "{} #{i}: {s:?} {id} {name:?} {tag:?} {custom:?} {sink:?}",stringify!($f))
            }
        }
        macro_rules! dynamic {
            ($f:ident($($x:expr),*)) => {
                assert_eq!(adapter::$f($($x),*).map_err(|e| e as u32),
                    rust::$f($($x),*).map_err(|e| e as u32),
                    "{} #{i}: {s:?} {id} {name:?} {tag:?}",stringify!($f))
            }
        }
        // The parts the adapter lends at 2^28 bytes, at the smallest sizes K takes.
        let part = [32, 33, 38, 47, 64][i as usize % 5];
        macro_rules! parted {
            ($f:ident, $g:ident($($x:expr),*)) => {
                assert_eq!(adapter::$f($($x),*, part).map_err(|e| e as u32),
                    rust::$g($($x),*).map_err(|e| e as u32),
                    "{} #{i} part {part}: {s:?} {name:?}", stringify!($f))
            }
        }
        assert_eq!(adapter::escape_inline_script_in(s, part), rust::escape_inline_script(s),
                   "script #{i} part {part}: {s:?}");
        assert_eq!(adapter::escape_inline_style_in(s, part), rust::escape_inline_style(s),
                   "style #{i} part {part}: {s:?}");
        parted!(admit_dynamic_svg_attr_in, admit_dynamic_svg_attr(name, s));
        same!(escape_inline_script(s));
        same!(escape_inline_style(s));
        same!(href_runtime_js(custom));
        same!(route_href_runtime_js(custom));
        same!(fragment_href_runtime_js(custom));
        same!(runtime_safe_href_js(custom));
        same!(allowed_schemes(sink, custom));
        same!(allowed_schemes_pattern(sink, custom));
        same!(admit_url_scheme(s, sink, custom));
        let hook = match i % 3 {
            0 => s.to_owned(),
            1 => format!("{s}function routeHref(r){{}}"),
            _ => format!("function routeHref({s}function routeHref("),
        };
        assert_eq!(
            adapter::wrap_fragment_href(&hook),
            wrap_fragment_href(&hook),
            "{hook:?}"
        );
        assert_eq!(
            adapter::wrap_fragment_href_in(&hook, part),
            wrap_fragment_href(&hook),
            "part {part}: {hook:?}"
        );
        dynamic!(admit_dynamic_svg_tag(
            tag,
            if i % 2 == 0 { 0 } else { id as usize }
        ));
        dynamic!(namespace_svg_def_id(id, s));
        dynamic!(svg_local_ref(id, s));
        dynamic!(admit_dynamic_svg_attr(name, s));
        dynamic!(admit_dynamic_css_value(s));
        dynamic!(admit_mathml_tag_and_attr(tag, attr));
        if i % 64 == 0 {
            invalid(i, &mut rng);
            bad += 1;
        }
        if i % 16 == 0 {
            let depth = if i % 2 == 0 { 0 } else { id as usize };
            macro_rules! poisoned {
                ($f:expr) => {
                    assert_eq!(quietly(|| $f).is_err(), true,
                        "{} answered while every K call failed: #{i} {s:?}", stringify!($f))
                }
            }
            poisoned!(adapter::escape_inline_script(s));
            poisoned!(adapter::escape_inline_style(s));
            poisoned!(adapter::image_runtime_js());
            poisoned!(adapter::media_runtime_js());
            poisoned!(adapter::href_runtime_js(custom));
            poisoned!(adapter::route_href_runtime_js(custom));
            poisoned!(adapter::fragment_href_runtime_js(custom));
            poisoned!(adapter::wrap_fragment_href(&hook));
            poisoned!(adapter::admit_dynamic_svg_tag(tag, depth));
            poisoned!(adapter::namespace_svg_def_id(id, s));
            poisoned!(adapter::svg_local_ref(id, s));
            poisoned!(adapter::admit_dynamic_svg_attr(name, s));
            poisoned!(adapter::admit_dynamic_css_value(s));
            poisoned!(adapter::admit_mathml_tag_and_attr(tag, attr));
            poisoned!(adapter::admit_url_scheme(s, sink, custom));
            poisoned!(adapter::allowed_schemes(sink, custom));
            poisoned!(adapter::allowed_schemes_pattern(sink, custom));
            poisoned!(adapter::runtime_safe_href_js(custom));
            poisoned += 18;
        }
    }
    assert_eq!(adapter::DYNAMIC_SVG_CORE_TAGS, rust::DYNAMIC_SVG_CORE_TAGS);
    assert_eq!(
        adapter::DYNAMIC_SVG_LOCAL_DEFS_TAGS,
        rust::DYNAMIC_SVG_LOCAL_DEFS_TAGS
    );
    assert_eq!(adapter::MATHML_CORE_TAGS, rust::MATHML_CORE_TAGS);
    assert_eq!(
        adapter::RASTER_DATA_IMAGE_PATTERN,
        rust::RASTER_DATA_IMAGE_PATTERN
    );
    assert_eq!(adapter::image_runtime_js(), rust::image_runtime_js());
    assert_eq!(adapter::media_runtime_js(), rust::media_runtime_js());
    println!("{total} {bad} {} {poisoned}", check_unicode());
}

// The test body is copied verbatim into scratch. These calls observe its
// arguments and forward them to the pinned crate without changing assertions.
use contract_types::url::{self, UrlRefusal, UrlSink};

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn emit(op: &str, raw: &str, sink: UrlSink, schemes: &[&str], tag: u32, value: &str) {
    let custom = schemes.iter().map(|s| hex(s)).collect::<Vec<_>>().join(",");
    println!("{op}\t{}\t{}\t{}\t{custom}\t{tag}\t{}", hex(raw), sink as u32, schemes.len(), hex(value));
}

fn admit_url_scheme(raw: &str, sink: UrlSink, schemes: &[&str]) -> Result<(), UrlRefusal> {
    let result = url::admit_url_scheme(raw, sink, schemes);
    let (tag, detail) = match &result {
        Ok(()) => (0, ""),
        Err(UrlRefusal::ForbiddenScheme(s)) => (1, *s),
        Err(UrlRefusal::DisallowedDataUrl) => (2, ""),
        Err(UrlRefusal::SchemeRelative) => (3, ""),
        Err(UrlRefusal::UndeclaredScheme(s)) => (4, s.as_str()),
        Err(UrlRefusal::ControlCharacter) => (5, ""),
    };
    emit("admit", raw, sink, schemes, tag, detail);
    result
}

use url::allowed_schemes_pattern;
include!(env!("CT_CASE"));

fn main() {
    shared_table_refuses_javascript_custom_bypass_and_scheme_relative();
    let custom = ["A+B", "a.b", "Tel", "1no", "", "nonα", "https", "VBScript"];
    for sink in [UrlSink::Href, UrlSink::SvgHref, UrlSink::ImageSrc, UrlSink::MediaSrc] {
        for raw in [
            "", " ", ":", "a.b:", "  a+B:hi", "MAILTO:x", "tel:+1", "HTTP://a", "https:",
            "not-a-scheme/yes:no", "?a:b", "#x:y", "\\a:b", "/a:b", "  XyZ:: ",
            "é:x", "x:\u{7f}", "x:\u{80}", "x:\u{9f}", "x:\u{a0}", "\0",
            "//host\t", "1no:", "DATA:IMAGE/JPEG;BASE64,", "data:image/webp;base64,",
            "data:image/gif;base64,", "data:image/jpg;base64,", "vbscript:",
        ] {
            let _ = admit_url_scheme(raw, sink, &custom);
        }
    }
    let mut seed = 0x2454a3u32;
    for _ in 0..64 {
        let mut raw = String::new();
        for _ in 0..(seed % 21 + 1) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            raw.push(b"Ac+//x:?#.d\\  \t_"[(seed >> 28) as usize] as char);
        }
        let _ = admit_url_scheme(&raw, UrlSink::Href, &custom);
    }
}

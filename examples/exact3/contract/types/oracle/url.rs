// The test body is copied verbatim into scratch. These calls observe its
// arguments and forward them to the pinned crate without changing assertions.
use contract_types::url::{self, UrlRefusal, UrlSink};

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn emit(op: &str, raw: &str, sink: UrlSink, schemes: &[&str], tag: u32, value: &str) {
    let custom = schemes.iter().map(|s| hex(s)).collect::<Vec<_>>().join(",");
    println!(
        "{op}\t{}\t{}\t{}\t{custom}\t{tag}\t{}",
        hex(raw),
        sink as u32,
        schemes.len(),
        hex(value)
    );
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

fn allowed_schemes_pattern(sink: UrlSink, schemes: &[&str]) -> String {
    let result = url::allowed_schemes_pattern(sink, schemes);
    emit("pattern", "", sink, schemes, 0, &result);
    result
}

fn origin(raw: &str) -> Result<String, String> {
    let result = url::normalize_http_origin(raw);
    let (tag, text) = match &result {
        Ok(s) => (0, s),
        Err(s) => (1, s),
    };
    emit("origin", raw, UrlSink::Href, &[], tag, text);
    result
}
include!(env!("CT_ORIGIN"));
include!(env!("CT_CASE"));

fn main() {
    shared_table_refuses_javascript_custom_bypass_and_scheme_relative();
    an_origin_is_the_literal_head_of_the_url();
    for (i, prefix) in url::RASTER_DATA_IMAGE_PREFIXES.iter().enumerate() {
        emit(
            "prefix",
            "",
            [
                UrlSink::Href,
                UrlSink::ImageSrc,
                UrlSink::MediaSrc,
                UrlSink::SvgHref,
            ][i],
            &[],
            0,
            prefix,
        );
    }
    emit(
        "raster",
        "",
        UrlSink::Href,
        &[],
        0,
        url::RASTER_DATA_IMAGE_PATTERN,
    );
    for raw in [
        "",
        "://",
        "FТP://host",
        "http://",
        "http:///a",
        "https://:443",
        "https://a:443?b",
        "https://x:80#",
        "https://a b@c",
        "http://a\\b",
        "http://àÜ.xyz/path",
        "htt{p://a",
        "HTTP://ÉXAMPLE.COM:80/{x}",
        "http://[::1]:443",
        "https://a:b:443",
        "ftp://{x}",
    ] {
        let _ = origin(raw);
    }
    for c in [
        9, 13, 32, 133, 160, 5760, 8191, 8192, 8202, 8203, 8232, 8233, 8239, 8287, 12288, 65279,
    ] {
        let _ = origin(&format!("https://ab{}c", char::from_u32(c).unwrap()));
    }
    let custom = ["A+B", "a.b", "Tel", "1no", "", "nonα", "https", "VBScript"];
    for sink in [
        UrlSink::Href,
        UrlSink::SvgHref,
        UrlSink::ImageSrc,
        UrlSink::MediaSrc,
    ] {
        for schemes in [
            &custom[..],
            &[],
            &[
                "foo",
                "FOO",
                "a+b",
                "W.X",
                "mailto",
                "javascript",
                "DATA",
                "vbscript",
                "x-y",
                "z",
                "1xx",
                "tel",
                "h*",
            ],
        ] {
            emit(
                "list",
                "",
                sink,
                schemes,
                0,
                &url::allowed_schemes(sink, schemes).join(","),
            );
            allowed_schemes_pattern(sink, schemes);
            if sink == UrlSink::Href {
                emit(
                    "js",
                    "",
                    sink,
                    schemes,
                    0,
                    &url::runtime_safe_href_js(schemes),
                );
            }
        }
        for raw in [
            "",
            " ",
            ":",
            "a.b:",
            "  a+B:hi",
            "MAILTO:x",
            "tel:+1",
            "HTTP://a",
            "https:",
            "not-a-scheme/yes:no",
            "?a:b",
            "#x:y",
            "\\a:b",
            "/a:b",
            "  XyZ:: ",
            "é:x",
            "x:\u{7f}",
            "x:\u{80}",
            "x:\u{9f}",
            "x:\u{a0}",
            "\0",
            "//host\t",
            "1no:",
            "DATA:IMAGE/JPEG;BASE64,",
            "data:image/webp;base64,",
            "data:image/gif;base64,",
            "data:image/jpg;base64,",
            "vbscript:",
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
        let _ = origin(&format!("https://{raw}"));
    }
}

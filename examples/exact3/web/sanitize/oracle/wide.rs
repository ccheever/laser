// Text of 2^32 + 64 bytes, past the u32 length of a K slice. Each construct
// a part must carry sits across a 2^28-byte part boundary, and the hook
// across 2^32. The text ends in "data"; a ':' appended in place makes the
// SVG value refusable only by its last byte.
fn wide() {
    let n = (1usize << 32) + 64;
    let mut big = Vec::with_capacity(n + 1);
    big.resize(n, b'a');
    let mut put = |at: usize, text: &str| big[at..at + text.len()].copy_from_slice(text.as_bytes());
    put((1 << 28) - 3, "</StYle");
    put((2 << 28) - 2, "-->");
    put((3 << 28) - 1, "\u{2028}");
    put((4 << 28) - 2, "<!--");
    put((5 << 28) - 1, "\u{1F3B5}");
    put((1 << 32) - 9, "function routeHref(");
    put(n - 4, "data");
    let mut text = String::from_utf8(big).unwrap();
    let s = text.as_str();
    let mut checked = Vec::new();
    macro_rules! dynamic {
        ($f:ident($($x:expr),*)) => {{
            assert_eq!(adapter::$f($($x),*).map_err(|e| e as u32),
                       rust::$f($($x),*).map_err(|e| e as u32), "{}", stringify!($f));
            checked.push(stringify!($f($($x),*)));
        }};
    }
    dynamic!(admit_dynamic_svg_tag(s, 0));
    dynamic!(admit_dynamic_svg_tag(s, 1));
    dynamic!(namespace_svg_def_id(3, s));
    dynamic!(svg_local_ref(3, s));
    dynamic!(admit_dynamic_css_value(s));
    dynamic!(admit_mathml_tag_and_attr(s, None));
    dynamic!(admit_mathml_tag_and_attr("mi", Some((s, "0"))));
    dynamic!(admit_mathml_tag_and_attr("mi", Some(("dir", s))));
    dynamic!(admit_dynamic_svg_attr(s, "x"));
    dynamic!(admit_dynamic_svg_attr("fill", s));
    macro_rules! same {
        ($f:expr, $g:expr) => {{
            let (k, r) = ($f, $g);
            assert!(k == r, "{} differs", stringify!($f));
            checked.push(stringify!($f));
        }};
    }
    same!(adapter::escape_inline_script(s), rust::escape_inline_script(s));
    same!(adapter::escape_inline_style(s), rust::escape_inline_style(s));
    same!(adapter::wrap_fragment_href(s), wrap_fragment_href(s));
    text.push(':');
    let s = text.as_str();
    dynamic!(admit_dynamic_svg_attr("fill", s));
    // Contract types lends a URL in one u32 slice. Record that limit as a
    // result: the check fails if it is ever reached without being reported.
    let url = std::panic::catch_unwind(|| adapter::admit_url_scheme(s, rust::UrlSink::Href, &[]));
    let rust_url = rust::admit_url_scheme(s, rust::UrlSink::Href, &[]);
    println!(
        "{}",
        serde_json_free(n, &checked, url.is_err(), format!("{rust_url:?}"))
    );
}

fn serde_json_free(bytes: usize, checked: &[&str], url_panics: bool, rust_url: String) -> String {
    let list: Vec<String> = checked.iter().map(|c| format!("{c:?}")).collect();
    format!(
        "{{\"bytes\": {bytes}, \"equal\": [{}], \"contract_url_panics\": {url_panics}, \"rust_url\": {rust_url:?}}}",
        list.join(", ")
    )
}

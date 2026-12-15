extern crate web_sanitize_k;
use self::web_sanitize_k::{ct, k};
pub use contract_types::url::{UrlRefusal, UrlSink};

include!(env!("SANITIZE_CONSTANTS"));
include!(env!("SANITIZE_SCRIPT"));

pub fn escape_inline_style(raw: &str) -> String {
    write(raw.len(), |dst| {
        k::web_escape_inline_style(raw.as_bytes(), dst).unwrap()
    })
    .unwrap()
}

fn pack(custom: &[&str]) -> (Vec<u8>, Vec<u32>) {
    let mut data = Vec::new();
    let mut ends = Vec::new();
    for scheme in custom {
        data.extend_from_slice(scheme.as_bytes());
        ends.push(u32::try_from(data.len()).unwrap());
    }
    (data, ends)
}

fn url_string(raw: &str, mut call: impl FnMut(&mut [u8]) -> u64) -> (u32, String) {
    let mut tag = 0;
    let text = write(raw.len().max(512), |dst| {
        let result = call(dst);
        tag = (result >> 32) as u32;
        if tag == 7 {
            return -1;
        }
        assert!(tag <= 5);
        i64::from(result as u32)
    })
    .unwrap();
    (tag, text)
}

pub fn admit_url_scheme(raw: &str, sink: UrlSink, custom: &[&str]) -> Result<(), UrlRefusal> {
    let (data, ends) = pack(custom);
    let (tag, text) = url_string(raw, |dst| {
        ct::ct_admit_url_scheme(raw.as_bytes(), sink as u32, &data, &ends, dst).unwrap()
    });
    Err(match tag {
        0 => return Ok(()),
        1 => UrlRefusal::ForbiddenScheme(match text.as_str() {
            "javascript" => "javascript",
            "vbscript" => "vbscript",
            _ => panic!("unexpected static payload"),
        }),
        2 => UrlRefusal::DisallowedDataUrl,
        3 => UrlRefusal::SchemeRelative,
        4 => UrlRefusal::UndeclaredScheme(text),
        5 => UrlRefusal::ControlCharacter,
        _ => unreachable!(),
    })
}

pub fn allowed_schemes(sink: UrlSink, custom: &[&str]) -> Vec<String> {
    let (data, ends) = pack(custom);
    url_string("", |dst| {
        ct::ct_allowed_schemes(sink as u32, &data, &ends, dst).unwrap()
    })
    .1
    .split(',')
    .map(String::from)
    .collect()
}

pub fn allowed_schemes_pattern(sink: UrlSink, custom: &[&str]) -> String {
    let (data, ends) = pack(custom);
    url_string("", |dst| {
        ct::ct_allowed_schemes_pattern(sink as u32, &data, &ends, dst).unwrap()
    })
    .1
}

pub fn runtime_safe_href_js(custom: &[&str]) -> String {
    let (data, ends) = pack(custom);
    url_string("", |dst| {
        ct::ct_runtime_safe_href_js(&data, &ends, dst).unwrap()
    })
    .1
}

pub fn image_runtime_js() -> String {
    write(256, |dst| k::web_image_runtime_js(dst).unwrap()).unwrap()
}

pub fn media_runtime_js() -> String {
    write(256, |dst| k::web_media_runtime_js(dst).unwrap()).unwrap()
}

pub fn href_runtime_js(declared_custom_schemes: &[&str]) -> String {
    let (data, ends) = pack(declared_custom_schemes);
    write(256, |dst| {
        k::web_href_runtime_js(&data, &ends, dst).unwrap()
    })
    .unwrap()
}

pub fn route_href_runtime_js(declared_custom_schemes: &[&str]) -> String {
    let (data, ends) = pack(declared_custom_schemes);
    write(256, |dst| {
        k::web_route_href_runtime_js(&data, &ends, dst).unwrap()
    })
    .unwrap()
}

pub(crate) fn wrap_fragment_href(source: &str) -> Result<String, String> {
    match write(source.len(), |dst| {
        k::web_wrap_fragment_href(source.as_bytes(), dst).unwrap()
    }) {
        Ok(value) => Ok(value),
        Err(-10) => Err(write(128, |dst| k::web_sanitize_hook_error(dst).unwrap()).unwrap()),
        Err(rc) => panic!("invalid loan {rc}"),
    }
}

pub fn fragment_href_runtime_js(declared_custom_schemes: &[&str]) -> String {
    let (data, ends) = pack(declared_custom_schemes);
    write(512, |dst| {
        k::web_fragment_href_runtime_js(&data, &ends, dst).unwrap()
    })
    .unwrap()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DynamicSanitizeRefusal {
    ForbiddenTag,
    NestedSvg,
    ForbiddenAttribute,
    UnsafeReference,
    InvalidLocalId,
    UnsafeCssValue,
}

fn refusal(rc: i64) -> DynamicSanitizeRefusal {
    use DynamicSanitizeRefusal::*;
    match rc {
        -4 => ForbiddenTag,
        -5 => NestedSvg,
        -6 => ForbiddenAttribute,
        -7 => UnsafeReference,
        -8 => InvalidLocalId,
        -9 => UnsafeCssValue,
        _ => panic!("bad refusal {rc}"),
    }
}

fn admit(rc: i64) -> Result<(), DynamicSanitizeRefusal> {
    if rc == 0 {
        Ok(())
    } else {
        Err(refusal(rc))
    }
}

pub fn admit_dynamic_svg_tag(tag: &str, depth: usize) -> Result<(), DynamicSanitizeRefusal> {
    admit(
        k::web_admit_dynamic_svg_tag(tag.as_bytes(), u32::try_from(depth).unwrap_or(u32::MAX))
            .unwrap(),
    )
}

pub fn namespace_svg_def_id(
    sub_arena_id: u32,
    raw_id: &str,
) -> Result<String, DynamicSanitizeRefusal> {
    write(96, |dst| {
        k::web_namespace_svg_def_id(sub_arena_id, raw_id.as_bytes(), dst).unwrap()
    })
    .map_err(refusal)
}

pub fn svg_local_ref(sub_arena_id: u32, raw_id: &str) -> Result<String, DynamicSanitizeRefusal> {
    write(96, |dst| {
        k::web_svg_local_ref(sub_arena_id, raw_id.as_bytes(), dst).unwrap()
    })
    .map_err(refusal)
}

pub fn admit_dynamic_svg_attr(attr: &str, value: &str) -> Result<(), DynamicSanitizeRefusal> {
    admit(k::web_admit_dynamic_svg_attr(attr.as_bytes(), value.as_bytes()).unwrap())
}

pub fn admit_dynamic_css_value(value: &str) -> Result<(), DynamicSanitizeRefusal> {
    admit(k::web_admit_dynamic_css_value(value.as_bytes()).unwrap())
}

pub fn admit_mathml_tag_and_attr(
    tag: &str,
    attr: Option<(&str, &str)>,
) -> Result<(), DynamicSanitizeRefusal> {
    let (name, value) = attr.unwrap_or_default();
    admit(
        k::web_admit_mathml_tag_and_attr(
            tag.as_bytes(),
            u8::from(attr.is_some()),
            name.as_bytes(),
            value.as_bytes(),
        )
        .unwrap(),
    )
}

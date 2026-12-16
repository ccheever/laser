mod bindings {
    include!(concat!(env!("CAP"), "/abi/capture.rs"));
}
pub(crate) use bindings::*;
pub(crate) mod swift;
pub(crate) mod views;
use std::path::PathBuf;

pub(crate) fn bits(flags: &[bool]) -> u32 {
    flags
        .iter()
        .enumerate()
        .fold(0, |n, (i, &v)| n | ((v as u32) << i))
}

pub(crate) fn render(op: u32, flags: u32, part: u32, text: &str) -> String {
    let call = |dst: &mut [u8]| at_capture_render(op, flags, part, text.as_bytes(), dst).unwrap();
    let n = call(&mut []);
    let mut dst = vec![0; (-n).try_into().expect("K byte count")];
    assert_eq!(call(&mut dst), -n);
    String::from_utf8(dst).expect("K UTF-8")
}

pub(crate) fn window(kind: u32, source: &str, message: &str) -> String {
    let mut bytes = source.as_bytes();
    let mut first = true;
    let mut result = Vec::new();
    loop {
        let (chunk, tail) = bytes.split_at(bytes.len().min(1 << 24));
        let cursor = result.len();
        result.resize(cursor + chunk.len() + message.len() + 256, 0);
        let n = at_capture_window(
            kind,
            first,
            tail.is_empty(),
            chunk,
            message.as_bytes(),
            &mut result[cursor..],
        )
        .unwrap();
        assert!(n as usize <= result.len() - cursor);
        result.truncate(cursor + n as usize);
        if tail.is_empty() {
            break;
        }
        first = false;
        bytes = tail;
    }
    String::from_utf8(result).unwrap()
}

pub(crate) fn pair(op: u32, f: u32, t: &str, h: &mut String, s: &mut String) {
    h.push_str(&render(op, f, 0, t));
    s.push_str(&render(op, f, 1, t));
}

pub(crate) fn paths(sources: &mut Vec<PathBuf>, s: String) {
    let root = crate::root();
    sources.extend(s.lines().map(|name| root.join(name)));
}

#[allow(dead_code)]
pub(crate) mod tables {
    extern crate alloc;
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/capture_bridge/tables.rs"
    ));
}

pub fn clipboard_writer(
    plan: &exact_plan::Plan,
    manifest: &serde_json::Value,
) -> std::result::Result<bool, String> {
    select_writer(plan, manifest, true)
}

pub(crate) fn select_writer(
    plan: &exact_plan::Plan,
    manifest: &serde_json::Value,
    standalone: bool,
) -> std::result::Result<bool, String> {
    // A longer byte field cannot equal either literal. A full ABI window
    // retains that distinction without narrowing its length modulo 2^32.
    fn window(value: &str) -> &[u8] {
        &value.as_bytes()[..value.len().min(u32::MAX as usize)]
    }
    let mut granted = false;
    for (key, value) in manifest.as_object().into_iter().flatten() {
        for item in value.as_array().into_iter().flatten() {
            if let Some(word) = item.as_str() {
                granted = at_capture_allow(granted, window(key), window(word)).unwrap();
            }
        }
    }
    let t = tables::Tables::new(plan);
    let mut seen = vec![0; plan.actions.len()];
    let mut actions = vec![0; seen.len() + 1];
    match at_capture_select_writer(
        &t.p,
        &t.text,
        &plan.code,
        granted,
        standalone,
        &mut seen,
        &mut actions,
    )
    .unwrap()
    {
        0 => Ok(false),
        1 => Ok(true),
        code @ (2 | 3) => Err(render(17, code, 0, "")),
        5 => Err(render(15, 0, 0, "")),
        _ => unreachable!(),
    }
}

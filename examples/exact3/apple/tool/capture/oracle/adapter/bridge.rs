mod bindings {
    include!(concat!(env!("CAP"), "/abi/capture.rs"));
}
pub(crate) use bindings::*;
pub(crate) mod views;
pub(crate) mod swift;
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
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/capture_bridge/tables.rs"));
}

pub fn clipboard_writer(
    plan: &exact_plan::Plan,
    manifest: &serde_json::Value,
) -> std::result::Result<bool, String> {
    let mut granted = false;
    for (key, value) in manifest.as_object().into_iter().flatten() {
        for item in value.as_array().into_iter().flatten() {
            if let Some(word) = item.as_str() {
                granted |= at_capture_grant(key.as_bytes(), word.as_bytes()).unwrap();
            }
        }
    }
    let t = tables::Tables::new(plan);
    let mut seen = vec![0; plan.actions.len()];
    let mut actions = vec![0; seen.len()+1];
    match at_capture_writer(&t.p, &t.text, &plan.code, granted, &mut seen, &mut actions).unwrap() {
        0 => Ok(false),
        1 => Ok(true),
        code @ (2 | 3) => Err(render(17, code, 0, "")),
        _ => unreachable!(),
    }
}

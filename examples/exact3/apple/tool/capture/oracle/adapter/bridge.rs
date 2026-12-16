mod bindings {
    include!(concat!(env!("CAP"), "/abi/capture.rs"));
}
pub(crate) use bindings::*;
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

pub(crate) fn pair(op: u32, f: u32, t: &str, h: &mut String, s: &mut String) {
    h.push_str(&render(op, f, 0, t));
    s.push_str(&render(op, f, 1, t));
}

pub(crate) fn paths(sources: &mut Vec<PathBuf>, s: String) {
    let root = crate::root();
    sources.extend(s.lines().map(|name| root.join(name)));
}

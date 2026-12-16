#[allow(dead_code)]
#[path = "klink.rs"]
mod link;
#[allow(unused_imports)]
pub(crate) mod k {
    include!(concat!(env!("CC_WORK"), "/abi/library.rs"));
}
pub(crate) fn edit(src: &str, mode: u32) -> String {
    edit_windows(src, mode, 1 << 20).expect("anchor refused")
}
pub(crate) fn edit_windows(src: &str, mode: u32, window: usize) -> Option<String> {
    let mut s = src.as_bytes().to_vec();
    for step in 0..k::cc_steps(mode).unwrap() {
        let mut d = Vec::with_capacity(s.len() + 256);
        let mut state = [0; 2];
        let mut at: usize = 0;
        loop {
            let end = at.saturating_add(window).min(s.len());
            let start = d.len();
            d.resize(start + end - at + 256, 0);
            let n = if at == 0 && end == s.len() {
                k::cc_source(mode, step, &s, &mut d).unwrap()
            } else {
                k::cc_source_part(
                    mode,
                    step,
                    &s[at..end],
                    end == s.len(),
                    &mut state,
                    &mut d[start..],
                )
                .unwrap()
            };
            if n == u32::MAX {
                return None;
            }
            d.truncate(start + n as usize);
            if end == s.len() {
                break;
            }
            assert!(state[0] > 0);
            at += state[0] as usize;
        }
        s = d;
    }
    Some(String::from_utf8(s).unwrap())
}
pub fn press(s: &str) -> String {
    edit(s, 1)
}
pub fn scroll(s: &str) -> String {
    edit(s, 2)
}
pub fn parent(s: &str) -> String {
    edit(s, 3)
}
pub fn list(s: &str, windowed: bool) -> String {
    edit(s, 4 + windowed as u32)
}
pub fn repeated(s: &str) -> String {
    edit(s, 6)
}
pub fn signed_nan(s: &str) -> String {
    edit(s, 7)
}
pub fn keyed(s: &str) -> String {
    edit(s, 8)
}

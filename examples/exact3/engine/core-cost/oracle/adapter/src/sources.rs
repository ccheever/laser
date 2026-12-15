#[allow(dead_code)]
#[path = "klink.rs"]
mod link;
#[allow(unused_imports)]
pub(crate) mod k {
    include!(concat!(env!("CC_WORK"), "/abi/library.rs"));
}
pub(crate) fn edit(src: &str, mode: u32) -> String {
    let mut s = src.as_bytes().to_vec();
    for step in 0..k::cc_steps(mode).unwrap() {
        let mut d = vec![0; s.len() + 256];
        let n = k::cc_source(mode, step, &s, &mut d).unwrap();
        assert_ne!(n, u32::MAX, "anchor refused");
        d.truncate(n as usize);
        s = d;
    }
    String::from_utf8(s).unwrap()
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

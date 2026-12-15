pub fn word(buf: &mut Vec<u8>, n: u32) {
    buf.extend(n.to_le_bytes());
}
pub fn text(buf: &mut Vec<u8>, s: &str) {
    word(buf, u32::try_from(s.len()).unwrap());
    buf.extend(s.as_bytes());
}
pub fn get(buf: &[u8], pos: u32) -> &str {
    let b = &buf[pos as usize..];
    let len = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
    std::str::from_utf8(&b[4..4+len]).unwrap()
}

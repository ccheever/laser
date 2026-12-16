fn span(text: &mut String, base: usize, value: &str) -> u64 {
    let at = u32::try_from(base + text.len()).unwrap();
    text.push_str(value);
    (u64::from(at) << 32) | u64::from(u32::try_from(value.len()).unwrap())
}
fn view(text: &str, span: u64) -> &str {
    &text[(span >> 32) as usize..][..span as u32 as usize]
}
fn completion(state: &[u64]) -> Vec<u64> {
    vec![state[1], 0, 0, state[2], state[3], 0]
}
fn render(mut write: impl FnMut(&mut [u8]) -> u32) -> String {
    let mut dst = vec![0; 256];
    let n = write(&mut dst) as usize;
    if n > dst.len() {
        dst.resize(n, 0);
        assert_eq!(write(&mut dst) as usize, n);
    }
    dst.truncate(n);
    String::from_utf8(dst).unwrap()
}

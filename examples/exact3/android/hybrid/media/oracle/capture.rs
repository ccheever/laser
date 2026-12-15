pub fn words(items: &[u32]) -> Vec<u8> {
    items.iter().flat_map(|x| x.to_le_bytes()).collect()
}
pub fn capture(tag: u32, x: &[u32], src: &[u8], buf: &[u8], ids: &std::collections::BTreeSet<u32>) {
    let mut input = (x.len() as u32).to_le_bytes().to_vec();
    input.extend(words(x));
    input.extend(src);
    let mut result = (ids.len() as u32).to_le_bytes().to_vec();
    result.extend(ids.iter().flat_map(|x| x.to_le_bytes()));
    result.extend(buf);
    crate::ah_trace::emit(tag + 4, &input, &result);
}

pub fn call(src: &[u32]) -> Vec<u32> {
    let mut dst = vec![0; 640.max(src.len())];
    let n = lengths_k::la_lengths_probe(src, &mut dst).unwrap();
    assert!(n > 0);
    dst.truncate(n as usize);
    dst
}
pub fn arithmetic(p: AuthoredPercentage, b: U, count: i64, other: AuthoredPercentage) -> Vec<u32> {
    let mut a = vec![2];
    a.extend(percent(p));
    a.push(raw(b));
    a.extend(split(count as u64));
    a.extend(percent(other));
    call(&a)
}
pub fn number(p: AuthoredPercentage) -> Vec<u32> {
    arithmetic(p, U::ZERO, 0, AuthoredPercentage::default())
}
pub fn name(d: &[u32]) -> &'static str {
    match d.iter().map(|x| *x as u8).collect::<Vec<_>>().as_slice() {
        b"min-content" => "min-content",
        b"max-content" => "max-content",
        b"fit-content" => "fit-content",
        b"stretch" => "stretch",
        b"content" => "content",
        _ => unreachable!(),
    }
}

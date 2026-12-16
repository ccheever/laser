type Kernel = fn(u32, &[u8], &mut [u8], &mut [u32]) -> Result<u32, LaserError>;
fn next_capacity(cap: usize) -> Option<usize> {
    (cap < u32::MAX as usize).then(|| cap.saturating_mul(2).min(u32::MAX as usize))
}
#[test]
fn capacity_reaches_binding_limit() {
    assert_eq!(next_capacity(1 << 30), Some(1 << 31));
    assert_eq!(next_capacity(1 << 31), Some(u32::MAX as usize));
    assert_eq!(next_capacity(u32::MAX as usize), None);
}
fn call(f: Kernel, op: u32, s: &[u8]) -> Vec<u8> {
    assert!(
        pa_fits(u64::try_from(s.len()).unwrap()).unwrap(),
        "input exceeds portable length"
    );
    let mut cap = 128usize;
    loop {
        let mut d = vec![0; cap];
        let mut w = vec![0; cap];
        let n = f(op, s, &mut d, &mut w).expect("discard trapped analysis");
        match n {
            4294967294 => panic!("invalid plan index or bound"),
            4294967293 => panic!("analysis exceeds portable capacity"),
            _ => {}
        }
        if n != u32::MAX {
            assert!(n as usize <= cap);
            d.truncate(n as usize);
            #[cfg(pa_probe)]
            poison(op, &mut d);
            return d;
        }
        cap = next_capacity(cap).expect("analysis exceeds portable capacity");
    }
}
fn read_word(b: &[u8]) -> u32 {
    u32::from_le_bytes(b[..4].try_into().unwrap())
}
fn word(b: &[u8]) -> usize {
    read_word(b) as usize
}
fn bits(b: &[u8]) -> u64 {
    u64::from_le_bytes(b[..8].try_into().unwrap())
}
fn get<'a>(b: &mut &'a [u8]) -> &'a [u8] {
    let n = word(b);
    let v = &b[4..4 + n];
    *b = &b[n + 4..];
    v
}
fn string(b: &mut &[u8]) -> String {
    std::str::from_utf8(get(b)).unwrap().into()
}
fn put(b: &mut Vec<u8>, s: &str) {
    b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    b.extend(s.as_bytes())
}

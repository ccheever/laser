const QUADS: usize = 16384;

pub fn base64_encode(input: &[u8]) -> String {
    let mut dst = vec![0; input.len().div_ceil(3) * 4];
    let (a, b) = input.split_at(input.len().min(3 * QUADS));
    let mut used = 0;
    for src in std::iter::once(a).chain(b.chunks(3 * QUADS)) {
        let out = &mut dst[used..][..src.len().div_ceil(3) * 4];
        let n = pt::base_encode64(src, out).unwrap();
        assert_eq!(usize::try_from(n).unwrap(), out.len());
        used += out.len();
    }
    assert_eq!(used, dst.len());
    String::from_utf8(dst).unwrap()
}

pub fn base64_decode(input: &str) -> Result<Vec<u8>, PlaytestError> {
    let window = 4 * QUADS;
    let mut compact = vec![0; input.len()];
    let mut len = 0;
    for src in input.as_bytes().chunks(window) {
        let out = &mut compact[len..][..src.len()];
        len += usize::try_from(pt::pt_compact64(src, out).unwrap()).unwrap();
    }
    // Only the first window can have a partial quad. Thus the K length
    // check wins even if a bad character occurs in an earlier input chunk.
    let first = len - len.saturating_sub(1) / window * window;
    let (a, b) = compact[..len].split_at(first);
    let mut dst = vec![0; len / 4 * 3];
    let mut used = 0;
    for src in std::iter::once(a).chain(b.chunks(window)) {
        let out = &mut dst[used..][..src.len() / 4 * 3];
        let n = pt::pt_decode64(src, out).unwrap();
        let msg = match n {
            -2 => "invalid base64 length",
            -3 => "invalid base64 character",
            -4 => "invalid base64 padding",
            _ => {
                used += usize::try_from(n).unwrap();
                continue;
            }
        };
        return Err(PlaytestError::InputRefused(msg.into()));
    }
    dst.truncate(used);
    Ok(dst)
}

// Large public strings can exceed one ABI loan. Keep Rust responsible for
// owning the Vecs. K decides byte ranges, trimming, folding and publication.
const WINDOW: usize = 1 << 20;
pub fn tokens(list: &str) -> Vec<String> {
    use cl_ffi::ffi;
    if list.len() <= WINDOW {
        let mut bytes = vec![0; list.len()];
        let n = ffi::cl_controls_accept_tokens(list.as_bytes(), &mut bytes).unwrap() as usize;
        if n == 0 {
            return vec![];
        }
        return bytes[..n].split(|b| *b == 44).map(text).collect();
    }
    let mut dst = vec![0; WINDOW];
    let mut state = [0u64; 4];
    let mut result = Vec::new();
    let mut pending = Vec::new();
    let mut offset = 0;
    while offset < list.len() {
        let mut end = list.len().min(offset + WINDOW);
        while !list.is_char_boundary(end) {
            end -= 1;
        }
        let n = ffi::cl_controls_accept_part(
            &list.as_bytes()[offset..end],
            end == list.len(),
            &mut dst,
            &mut state,
        )
        .unwrap();
        assert!(n > 0 && n as usize <= end - offset);
        pending.extend_from_slice(&dst[..usize::try_from(state[2]).unwrap()]);
        if state[3] != 0 {
            pending.truncate(usize::try_from(state[1]).unwrap());
            if !pending.is_empty() {
                result.push(String::from_utf8(std::mem::take(&mut pending)).unwrap());
            }
            state = [0; 4];
        }
        offset += n as usize;
    }
    result
}
pub fn media(token: &str) -> bool {
    use cl_ffi::ffi::cl_controls_media_accept;
    let mut chunks = token.as_bytes().chunks(WINDOW);
    if !cl_controls_media_accept(chunks.next().unwrap_or_default()).unwrap() {
        return false;
    }
    // For a continuation K checks the same validated six-byte prefix
    // followed by the next subtype bytes. Non-ASCII subtype bytes fail.
    for part in chunks {
        let mut loan = token.as_bytes()[..6].to_vec();
        loan.extend_from_slice(part);
        if !cl_controls_media_accept(&loan).unwrap() {
            return false;
        }
    }
    true
}

pub fn reply_capacity(n: usize) -> usize {
    n.saturating_mul(2).min(u32::MAX as usize)
}

// Project only where K defines a bounded, equivalent spelling. No
// sub-slice borrowed by the ABI outlives its invocation.
pub fn private_loan(op: u32, s: &str) -> Option<Vec<u8>> {
    if !matches!(op, 2 | 3 | 26 | 27) || s.len() <= 128 {
        return None;
    }
    let mut state = [0u64; 13];
    let mut buf = vec![0; 128];
    let mut offset = 0usize;
    loop {
        let mut end = s.len().min(offset.saturating_add(WINDOW));
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        let last = end == s.len();
        let size = cl_ffi::ffi::cl_controls_loan(
            op,
            &s.as_bytes()[offset..end],
            last,
            &mut buf,
            &mut state,
        )
        .unwrap() as usize;
        assert!(size <= buf.len());
        if last {
            buf.truncate(size);
            return Some(buf);
        }
        offset = end;
    }
}

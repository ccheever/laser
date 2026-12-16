pub(crate) fn string(s: &str) -> String {
    quote_in_chunks(s, ((u32::MAX - 2) / 4) as usize)
}

// Each Unicode scalar is independent. The writer emits at most four
// bytes per input byte plus its two delimiters, including on retries.
pub(super) fn quote_in_chunks(mut s: &str, limit: usize) -> String {
    let mut output = Vec::new();
    loop {
        let mut end = s.len().min(limit);
        while !s.is_char_boundary(end) { end -= 1; }
        let (part, rest) = s.split_at(end);
        let mut dst = vec![0; part.len() + 2];
        loop {
            let n = crate::dt_ffi::cli_string(part.as_bytes(), &mut dst).unwrap();
            if n == -1 {
                dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
                continue;
            }
            dst.truncate(usize::try_from(n).unwrap());
            break;
        }
        let first = usize::from(!output.is_empty());
        let last = dst.len() - usize::from(!rest.is_empty());
        output.extend_from_slice(&dst[first..last]);
        if rest.is_empty() { return String::from_utf8(output).unwrap(); }
        s = rest;
    }
}

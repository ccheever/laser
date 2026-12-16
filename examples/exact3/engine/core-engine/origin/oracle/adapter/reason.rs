fn origin_reason(tag: u32, detail: &str) -> String {
    origin_reason_parts(tag, detail, u32::MAX - 64)
}

fn origin_reason_parts(tag: u32, mut detail: &str, capacity: u32) -> String {
    // Identify K's framing once for multipart results. Remove duplicate
    // framing between windows without interpreting any detail bytes.
    let mut frame = [0; 64];
    let (prefix, suffix) = if detail.len() > capacity as usize {
        let size = k::ce_origin_reason(tag, &[0], &mut frame).unwrap() as usize;
        let before = frame[..size].iter().position(|&b| b == 0).unwrap();
        (before, size - before - 1)
    } else {
        (0, 0)
    };
    let mut result = Vec::new();
    let mut skip = 0;
    loop {
        let part = origin_prefix(detail, capacity);
        let mut dst = vec![0; part.len() + 64];
        let size = k::ce_origin_reason(tag, part.as_bytes(), &mut dst).unwrap();
        let len = u32::try_from(size).unwrap() as usize;
        detail = &detail[part.len()..];
        if detail.is_empty() {
            if result.is_empty() {
                dst.truncate(len);
                return String::from_utf8(dst).unwrap();
            }
            result.extend_from_slice(&dst[skip..len]);
            return String::from_utf8(result).unwrap();
        }
        result.extend_from_slice(&dst[skip..len - suffix]);
        skip = prefix;
    }
}

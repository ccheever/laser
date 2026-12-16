// Lengths and offsets on the host use usize. The K accumulator spans
// consecutive scalar-aligned loans, including loans larger than one line.
fn window(s: &str, used: usize, reverse: bool, limit: usize) -> &[u8] {
    if reverse {
        let end = s.len() - used;
        let mut start = end.saturating_sub(limit);
        while !s.is_char_boundary(start) {
            start += 1;
        }
        &s.as_bytes()[start..end]
    } else {
        let mut end = s.len().min(used + limit);
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        &s.as_bytes()[used..end]
    }
}

fn matched(a: &str, b: &str, reverse: bool) -> usize {
    let mut n = [0u64];
    let mut limit = 4;
    loop {
        let offset = n[0] as usize;
        if !k::host_match(
            window(a, offset, reverse, limit),
            window(b, offset, reverse, limit),
            reverse,
            &mut n,
        )
        .unwrap()
        {
            return n[0] as usize;
        }
        limit = 65536;
    }
}
pub fn range(a: &str, b: &str) -> std::ops::Range<usize> {
    let start = matched(a, b, false);
    let suffix = matched(&a[start..], &b[start..], true);
    start..a.len() - suffix
}

pub fn changed(a: &str, b: &str) -> Option<[u32; 4]> {
    let span = range(a, b);
    if !k::host_edit_exists(a.len() as u64, b.len() as u64, span.start as u64).unwrap() {
        return None;
    }
    let mut pos = [1, 1];
    let mut advance = |bytes: &[u8]| {
        for part in bytes.chunks(65536) {
            assert!(k::host_position(part, &mut pos).unwrap());
        }
        pos
    };
    let [line, col] = advance(&a.as_bytes()[..span.start]);
    let [end_line, end_col] = advance(&a.as_bytes()[span]);
    Some([line, col, end_line, end_col])
}

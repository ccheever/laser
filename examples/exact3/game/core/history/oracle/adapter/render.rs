fn render(f: &mut fmt::Formatter<'_>, tag: u32, a: u64, b: u64, text: &str) -> fmt::Result {
    const PART: usize = 16384;
    let mut dst = vec![0; text.len().min(PART) + 384];
    let mut start = 0;
    loop {
        let end = text.floor_char_boundary((start + PART).min(text.len()));
        let part = &text.as_bytes()[start..end];
        let len = if text.len() <= PART {
            crate::history::gc_history_display(&mut dst, tag, a, b, part)
        } else {
            crate::history::gc_history_display_piece(&mut dst, tag, a, b, part, start == 0, end == text.len())
        }.map_err(|_| fmt::Error)?;
        let bytes = dst.get(..len as usize).ok_or(fmt::Error)?;
        f.write_str(std::str::from_utf8(bytes).map_err(|_| fmt::Error)?)?;
        if end == text.len() { return Ok(()); }
        start = end;
    }
}

// Fragment only exposes development text through Display. Its formatter
// writes that private String verbatim. Lend the code and text separately.
fn render_content(f: &mut fmt::Formatter<'_>, code: &str, text: &str, delivery: bool) -> fmt::Result {
    const PART: usize = 16384;
    let mut dst = vec![0; text.len().max(code.len()).min(PART) + 5];
    let (mut c, mut t) = (code, text);
    loop {
        let ci = c.floor_char_boundary(PART);
        let ti = t.floor_char_boundary(PART);
        let n = crate::history::gc_history_fragment(
            &mut dst, &c.as_bytes()[..ci], &t.as_bytes()[..ti], delivery,
        ).map_err(|_| fmt::Error)?;
        let bytes = dst.get(..n as usize).ok_or(fmt::Error)?;
        f.write_str(std::str::from_utf8(bytes).map_err(|_| fmt::Error)?)?;
        if delivery {
            c = &c[ci..];
            if c.is_empty() { return Ok(()); }
        } else {
            t = &t[ti..];
            if t.is_empty() { return Ok(()); }
        }
    }
}

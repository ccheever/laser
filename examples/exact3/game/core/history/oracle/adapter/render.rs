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

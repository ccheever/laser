fn offset(text: &str, at: Span) -> usize {
    k::ses_edit_offset(text.as_bytes(), at.line, at.col)
        .unwrap()
        .try_into()
        .unwrap()
}
fn byte_range(text: &str, begin: Span, end: Span) -> Range<usize> {
    offset(text, begin)..offset(text, Span::point(end.line, end.end_col))
}
fn line_start(text: &str, at: usize) -> usize {
    k::ses_edit_line_start(text.as_bytes(), at.try_into().unwrap())
        .unwrap()
        .try_into()
        .unwrap()
}
fn removal_range(text: &str, attr: Range<usize>) -> Range<usize> {
    let mut dst = [0; 2];
    assert!(k::ses_edit_removal(
        text.as_bytes(),
        attr.start.try_into().unwrap(),
        attr.end.try_into().unwrap(),
        &mut dst
    )
    .unwrap());
    dst[0] as usize..dst[1] as usize
}
fn splice(text: &str, cut: Range<usize>, replacement: &str) -> String {
    let mut dst = vec![0; (text.len() + replacement.len()).min(u32::MAX as usize)];
    let n = k::ses_edit_splice(
        text.as_bytes(),
        replacement.as_bytes(),
        cut.start.try_into().unwrap(),
        cut.end.try_into().unwrap(),
        &mut dst,
    )
    .unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}
pub(crate) fn changed_lines(text: &str, cut: Range<usize>, replacement: &str) -> Vec<String> {
    let mut dst = vec![0; (4 * text.len() + 2 * replacement.len() + 4).min(u32::MAX as usize)];
    let n = k::ses_edit_changed_lines(
        text.as_bytes(),
        replacement.as_bytes(),
        cut.start.try_into().unwrap(),
        cut.end.try_into().unwrap(),
        &mut dst,
    )
    .unwrap();
    dst.truncate(n.try_into().unwrap());
    std::str::from_utf8(&dst)
        .unwrap()
        .split_terminator('\n')
        .map(str::to_owned)
        .collect()
}

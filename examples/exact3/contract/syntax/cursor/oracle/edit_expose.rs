pub(crate) fn unpack(e: Edit) -> (Span, Span, String) {
    (e.start, e.end, e.text)
}

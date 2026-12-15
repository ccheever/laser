pub(crate) fn observe_edit(edit: &Edit) -> (Span, Span, &str) {
    (edit.start, edit.end, &edit.text)
}

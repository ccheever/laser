pub(super) fn window_error(name: &str, span: Span) -> TypeError {
    let mut dst = vec![0; 256 + 2 * name.len()];
    let answer = format_ffi::ct_collections_window(&[], name.as_bytes(), &[], &[], &[], &mut dst).unwrap();
    assert_eq!(answer >> 32, 1);
    dst.truncate(answer as u32 as usize);
    TypeError { id: "type-collection-window", message: String::from_utf8(dst).unwrap(), span }
}

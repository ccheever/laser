pub(crate) fn words(text: &str) -> impl Iterator<Item = &str> {
    let mut pairs = vec![0; text.len() + 1];
    let n = crate::ffi::cl_theme_scan_words(text.as_bytes(), &mut pairs).unwrap();
    assert_ne!(n, u32::MAX);
    (0..n as usize).map(move |i| {
        let a = pairs[2 * i] as usize;
        &text[a..a + pairs[2 * i + 1] as usize]
    })
}

pub(crate) fn dotted_name(word: &str) -> bool {
    crate::ffi::cl_theme_scan_dotted_name(word.as_bytes()).unwrap()
}

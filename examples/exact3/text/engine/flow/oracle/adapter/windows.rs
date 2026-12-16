// The generated owner ABI accepts a bounded scalar-aligned loan per call.
// K requests replays from the immutable source. No run is buffered here.
pub(crate) fn collapse_windows(text: &str, size: usize) -> alloc::borrow::Cow<'_, str> {
    use alloc::borrow::Cow;
    let mut owner = paragraph_k::host::Session::new(1).unwrap();
    owner.create(0).unwrap();
    let mut reply = [0u64;2];
    let mut page = Vec::new();
    let mut output = Vec::new();
    loop {
        let at = reply[0] as usize;
        let end = text.floor_char_boundary(text.len().min(at.saturating_add(size)));
        let input = &text.as_bytes()[at..end];
        let status = owner.window(0, input, text.len() as u64, &mut page, &mut reply).unwrap();
        output.extend_from_slice(&page[..reply[1] as usize]);
        match status {
            -3 => return Cow::Borrowed(text),
            -2 => {
                page.resize(size+1, 0);
                output.reserve_exact(text.len());
            }
            1 => (),
            0 => return Cow::Owned(String::from_utf8(output).unwrap()),
            e => panic!("window refused {e}"),
        }
    }
}


fn location(at: At) -> Vec<u8> {
    let file = at.file().as_bytes();
    let position = crate::k::GsAt {
        file: crate::k::GsSpan { first: 0, count: file.len().try_into().unwrap() },
        line: at.line(),
        column: at.column(),
    };
    let mut out = vec![0; (file.len() + 22).min(u32::MAX as usize)];
    let n = crate::k::gs_at_text(&mut out, file, &position).unwrap();
    assert_ne!(n, u32::MAX);
    out.truncate(n as usize);
    out
}

pub(crate) fn read(
    buffer: &ProtocolObject<dyn MTLBuffer>,
    row: usize,
    pitch: usize,
    height: usize,
) -> Result<Vec<u8>, &'static str> {
    let mut job = [0; 5];
    let length = buffer.length();
    assert!(gm_limits::gm_native_rows(
        &mut job, length as u64, row as u64, pitch as u64, height as u64
    ).unwrap());
    let base = contents(buffer)?.as_ptr();
    let mut bytes = Vec::with_capacity(job[4] as usize);
    let mut span = [0; 2];
    while gm_limits::gm_native_next_row(&mut job, &mut span).unwrap() {
        let [at, count] = span.map(|n| n as usize);
        // Defend the unsafe operation even if a future ABI produces bad offsets.
        assert!(at <= length && count <= length - at);
        // SAFETY: the completed GPU buffer is retained and K requests initialized
        // row payloads only. The native loan excludes the padding.
        bytes.extend_from_slice(unsafe { std::slice::from_raw_parts(base.add(at), count) });
    }
    Ok(bytes)
}

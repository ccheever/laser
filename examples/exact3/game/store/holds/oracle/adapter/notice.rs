    let previous = conflict.map_or(at, |c| c.at);
    let detail = conflict.map_or_else(
        || crate::k::GsConflict { at: u32::MAX, ..Default::default() },
        |c| c.detail,
    );
    let sources = [read, held, at.file().as_bytes(), previous.file().as_bytes()];
    let mut literals = [0u8; 512];
    let mut spans = [0u64; 32];
    let n = crate::k::gs_notice(&mut literals, &mut spans, door as u32, reading,
        index, generation, location(at), location(previous), &detail).unwrap();
    let mut bytes = Vec::new();
    for &span in &spans[..n as usize] {
        let start = span as u32 as usize;
        let len = (span >> 32) as usize;
        bytes.extend_from_slice(if len == 0 {
            sources[start - 1]
        } else {
            &literals[start..start + len]
        });
    }
    panic!("{}", String::from_utf8(bytes).unwrap());
}

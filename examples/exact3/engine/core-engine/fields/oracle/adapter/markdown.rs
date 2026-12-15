    // K measures the workspace in words and the output in bytes.
    let limit = u32::MAX as usize;
    let mut scratch = vec![0u32; 4096];
    let mut bytes = vec![0u8; text.len().max(32)];
    let grow = |current: usize, minimum: usize| {
        let next = current.saturating_mul(2).max(minimum).min(limit);
        assert!(next > current, "Markdown exceeds K slice capacity");
        next
    };
    loop {
        let n = fields_bindings::ce_markdown_text(text.as_bytes(), &mut scratch, &mut bytes).unwrap();
        match n {
            -1 => {
                let next = grow(scratch.len(), scratch[0] as usize);
                scratch = vec![0; next];
            }
            -3 => bytes = vec![0; grow(bytes.len(), 0)],
            _ => {
                bytes.truncate(usize::try_from(n).expect("invalid Markdown input"));
                return String::from_utf8(bytes).unwrap();
            }
        }
    }

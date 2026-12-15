    fn render(text: &[u8]) -> Vec<u8> {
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
            let n = fields_bindings::ce_markdown_text(text, &mut scratch, &mut bytes).unwrap();
            match n {
                -1 => {
                    let next = grow(scratch.len(), scratch[0] as usize);
                    scratch = vec![0; next];
                }
                -3 => bytes = vec![0; grow(bytes.len(), 0)],
                _ => {
                    bytes.truncate(usize::try_from(n).expect("invalid Markdown input"));
                    return bytes;
                }
            }
        }
    }
    const PAGE: usize = 8 * 1024 * 1024;
    let mut input = text.as_bytes();
    if input.len() <= PAGE {
        return String::from_utf8(render(input)).unwrap();
    }
    let edge = fields_bindings::ce_fields_markdown_edges(
        &input[..2], &input[input.len()-2..]).unwrap() as usize;
    let body = &input[edge..input.len()-edge];
    if body.chunks(PAGE).all(|c| fields_bindings::ce_fields_markdown_literal(c).unwrap()) {
        let mut result = Vec::with_capacity(body.len());
        for part in body.chunks(PAGE) {
            result.extend(render(part));
        }
        return String::from_utf8(result).unwrap();
    }
    let mut result = Vec::new();
    while input.len() > PAGE {
        let cut = fields_bindings::ce_fields_markdown_cut(&input[..PAGE]).unwrap() as usize;
        if cut == 0 { break; }
        result.extend(render(&input[..cut]));
        result.extend_from_slice(&input[cut..cut+2]);
        input = &input[cut+2..];
    }
    result.extend(render(input));
    String::from_utf8(result).unwrap()

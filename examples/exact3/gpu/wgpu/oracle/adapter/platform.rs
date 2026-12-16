// The K ABI uses u32 lengths. Request one complete UTF-8 piece at a time
// with room for all constant text. A String can span many such loans.
fn platform_reason(code: u32, value: u32, detail: &str) -> String {
    platform_parts(code, value, detail, 1 << 20)
}

fn platform_parts(code: u32, value: u32, detail: &str, limit: usize) -> String {
    let mut output = Vec::new();
    let mut at: usize = 0;
    loop {
        let end = detail.floor_char_boundary(at.saturating_add(limit).min(detail.len()));
        let first = at == 0;
        let last = end == detail.len();
        let part = &detail.as_bytes()[at..end];
        let write = |dst: &mut [u8]| {
            if first && last {
                k::wg_platform_reason(code, value, part, dst).unwrap()
            } else {
                k::wg_platform_part(code, value, part, first, last, dst).unwrap()
            }
        };
        let start = output.len();
        let count = write(&mut []) as usize;
        output.resize(start + count, 0);
        assert_eq!(write(&mut output[start..]) as usize, count);
        if last { break; }
        assert!(end > at);
        at = end;
    }
    String::from_utf8(output).unwrap()
}

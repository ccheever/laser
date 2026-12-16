fn report_text(code: u32, name: &str, detail: &str, fields: [u32; 3]) -> String {
    let mut bytes = Vec::new();
    let mut buffer = [0; 4224];
    let mut part = 0;
    loop {
        let src = [name, detail][part as usize].as_bytes();
        let mut at = 0;
        loop {
            let end = src.len().min(at + 4096);
            let result = crate::ffi::gb_message(
                code, part, at == 0, end == src.len(), &src[at..end], &fields, &mut buffer,
            ).unwrap();
            assert_ne!(result, u64::MAX);
            bytes.extend_from_slice(&buffer[..result as u32 as usize]);
            if end == src.len() {
                part = (result >> 32) as u32;
                break;
            }
            at = end;
        }
        if part == 0 {
            return String::from_utf8(bytes).unwrap();
        }
    }
}

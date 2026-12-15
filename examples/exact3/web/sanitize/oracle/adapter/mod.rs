mod k {
    include!(env!("BINDINGS"));
}

// The result owns the loan on success. A capacity refusal drops its draft.
fn write(mut size: usize, mut call: impl FnMut(&mut [u8]) -> i64) -> Result<String, i64> {
    let limit = u32::MAX as usize;
    loop {
        let mut bytes = vec![0; size];
        let n = call(&mut bytes);
        if n == -1 && size < limit {
            size = size.saturating_mul(2).max(16).min(limit);
            continue;
        }
        if n < 0 {
            return Err(n);
        }
        assert!(n as usize <= bytes.len());
        bytes.truncate(n as usize);
        return Ok(String::from_utf8(bytes).unwrap());
    }
}

pub fn escape_inline_script(raw: &str) -> String {
    write(raw.len(), |dst| {
        k::web_escape_inline_script(raw.as_bytes(), dst).unwrap()
    })
    .unwrap()
}

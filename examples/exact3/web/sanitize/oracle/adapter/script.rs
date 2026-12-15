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

// A K slice has a u32 length. Text is lent in parts of at most PART bytes,
// so any length crosses. K decides how many bytes of each part it consumes
// and carries what it needs in `state`; Rust lends the bytes and owns the
// output, writing each part's result straight after the previous one.
const PART: usize = 1 << 28;

fn parts(
    raw: &[u8],
    part: usize,
    state: &mut [u32],
    mut call: impl FnMut(&[u8], u8, &mut [u32], &mut [u8]) -> i64,
) -> Result<String, i64> {
    let limit = u32::MAX as usize;
    let mut out = Vec::new();
    let mut at = 0;
    loop {
        let end = raw.len().min(at + part);
        let last = u8::from(end == raw.len());
        let start = out.len();
        let mut size = (end - at).max(16);
        loop {
            out.resize(start + size, 0);
            let n = call(&raw[at..end], last, state, &mut out[start..]);
            if n == -1 && size < limit {
                size = size.saturating_mul(2).min(limit);
                continue;
            }
            if n < 0 {
                return Err(n);
            }
            out.truncate(start + n as usize);
            break;
        }
        if last == 1 {
            return Ok(String::from_utf8(out).unwrap());
        }
        assert!(state[0] > 0, "K consumed nothing of a full part");
        at += state[0] as usize;
    }
}

pub fn escape_inline_script(raw: &str) -> String {
    escape_inline_script_in(raw, PART)
}

pub(crate) fn escape_inline_script_in(raw: &str, part: usize) -> String {
    parts(raw.as_bytes(), part, &mut [0; 2], |piece, last, state, dst| {
        k::web_escape_inline_script_part(piece, last, state, dst).unwrap()
    })
    .unwrap()
}

// Foreign storage stays borrowed. K chooses the chunks and the only
// property of a compared field the state machines use, equality.
use super::*;

pub(super) fn compare(a: &[u8], b: &[u8]) -> (&'static [u8], &'static [u8]) {
    let (mut start, mut end) = (0, 0);
    loop {
        let result = ffi::studio_compare_window(
            a.len() as u64,
            b.len() as u64,
            end as u64,
            &a[start..end],
            &b[start..end],
        )
        .unwrap();
        match result {
            -1 => return (b"", b"x"),
            0 => return (b"", b""),
            n => {
                start = end;
                end += usize::try_from(n).unwrap();
            }
        }
    }
}

pub(super) fn verdict(tag: Verdict) -> String {
    let mut dst = [0; 32];
    let n = ffi::studio_verdict(tag as u32, &mut dst).unwrap();
    String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap()
}

pub(super) fn digest(design: &[u8], source: &[u8], chunk: usize) -> String {
    let mut value = 0;
    let mut first = true;
    for bytes in [design, source] {
        let mut remaining = bytes;
        loop {
            let (part, rest) = remaining.split_at(remaining.len().min(chunk));
            value = ffi::studio_hash_chunk(value, first, rest.is_empty(), part).unwrap();
            if rest.is_empty() {
                break;
            }
            first = false;
            remaining = rest;
        }
        first = false;
    }
    let mut dst = [0; 16];
    assert!(ffi::studio_hash_text(value, &mut dst).unwrap());
    String::from_utf8(dst.to_vec()).unwrap()
}

// Assemble the string as a sequence of borrowed ranges. The control
// bytes occur only in the template, never in data scanned as instructions.
pub(super) fn message(reason: u32, fix: bool, fields: [&str; 3], number: u64) -> String {
    let mut buf = [0; 128];
    let n = ffi::studio_text(reason, fix, b"\x01", b"\x02", b"\x03", number, &mut buf).unwrap();
    let template = &buf[..usize::try_from(n).unwrap()];
    let mut out = Vec::new();
    let mut at = 0;
    while at < template.len() {
        let word = ffi::studio_piece(template, at as u32).unwrap();
        let next = (word as u32) as usize;
        assert!(next > at);
        out.extend_from_slice(match word >> 32 {
            0 => &template[at..next],
            field => fields[index(field - 1)].as_bytes(),
        });
        at = next;
    }
    String::from_utf8(out).unwrap()
}

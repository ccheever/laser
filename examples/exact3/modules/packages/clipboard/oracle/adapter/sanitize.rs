use crate::kernel::*;
include!("constants.rs");

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SanitizeError {
    PayloadTooLarge { bytes: usize, max: usize },
    InvalidPngSignature,
    TruncatedChunk,
    InvalidChunkType { chunk_type: [u8; 4] },
    BadChunkCrc { chunk_type: [u8; 4] },
    MissingIhdr,
    MissingIend,
    UnknownCriticalChunk { chunk_type: [u8; 4] },
}
impl SanitizeError {
    pub fn code(&self) -> &'static str {
        crate::ffi::ExactClipboardStatus::of(self).code()
    }
}
pub fn crc32_ieee(data: &[u8]) -> u32 {
    let mut parts = data.chunks(1 << 28);
    let first = clip_crc(parts.next().unwrap_or_default()).unwrap();
    parts.fold(first, |crc, part| base_crc32(crc, part, false).unwrap())
}
fn result(word: u64, bytes: usize, mut dst: Vec<u8>) -> Result<Vec<u8>, SanitizeError> {
    use SanitizeError::*;
    let chunk_type = (word as u32).to_le_bytes();
    Err(match word >> 32 {
        0 => {
            dst.truncate(usize::try_from(word).unwrap());
            return Ok(dst);
        }
        1 => PayloadTooLarge {
            bytes,
            max: MAX_CLIPBOARD_BYTES,
        },
        2 => InvalidPngSignature,
        3 => TruncatedChunk,
        4 => InvalidChunkType { chunk_type },
        5 => BadChunkCrc { chunk_type },
        6 => MissingIhdr,
        7 => MissingIend,
        8 => UnknownCriticalChunk { chunk_type },
        _ => unreachable!("unexpected K result {word}"),
    })
}
pub fn sanitize_png(data: &[u8]) -> Result<Vec<u8>, SanitizeError> {
    if !clip_limit(data.len() as u64).unwrap() {
        return result(1 << 32, data.len(), vec![]);
    }
    let mut buf = vec![0; data.len()];
    result(clip_png(data, &mut buf).unwrap(), data.len(), buf)
}
pub(crate) fn html(data: &[u8]) -> Result<Vec<u8>, crate::ffi::ExactClipboardStatus> {
    if !clip_limit(data.len() as u64).unwrap() {
        let mut rest = data;
        while !rest.is_empty() {
            let n = rest.len().min(1 << 26);
            let next = clip_utf8_window(&rest[..n], n == rest.len()).unwrap();
            if next < 0 {
                return Err(crate::ffi::ExactClipboardStatus::InvalidUtf8);
            }
            rest = &rest[usize::try_from(next).unwrap()..];
        }
        return Err(crate::ffi::ExactClipboardStatus::PayloadTooLarge);
    }
    let cap = clip_reserve(3, data.len() as u64, 0).unwrap() as usize;
    let mut buf = vec![0; cap];
    let mut link = vec![0; cap];
    loop {
        let word = clip_html(data, &mut buf, &mut link).unwrap();
        match word >> 32 {
            11 => buf.resize(crate::grow(buf.len()), 0),
            9 => return Err(crate::ffi::ExactClipboardStatus::InvalidUtf8),
            _ => {
                return result(word, data.len(), buf)
                    .map_err(|e| crate::ffi::ExactClipboardStatus::of(&e))
            }
        }
    }
}
pub fn sanitize_html(text: &str) -> Result<String, SanitizeError> {
    if !clip_limit(text.len() as u64).unwrap() {
        return Err(SanitizeError::PayloadTooLarge {
            bytes: text.len(),
            max: MAX_CLIPBOARD_BYTES,
        });
    }
    Ok(String::from_utf8(html(text.as_bytes()).unwrap()).unwrap())
}
pub(crate) fn plain_text(text: &str) -> String {
    let mut buf = vec![0; text.len()];
    let n = clip_plain(text.as_bytes(), &mut buf).unwrap();
    assert_eq!(n >> 32, 0);
    buf.truncate(usize::try_from(n).unwrap());
    String::from_utf8(buf).unwrap()
}

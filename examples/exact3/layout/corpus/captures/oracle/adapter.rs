use crate::lc as k;

fn unpack(data: &[i32]) -> Frames {
    let count = data[0] as usize;
    data[1..1 + count * 17]
        .chunks_exact(17)
        .map(|row| {
            let list = |mask, i: usize| {
                (row[0] & mask != 0).then(|| {
                    let start = row[i] as u32 as usize;
                    data[start..start + 4 * row[i + 1] as usize]
                        .chunks_exact(4)
                        .map(|r| r.try_into().unwrap())
                        .collect()
                })
            };
            (row[0] != 0).then(|| Frame {
                rect: row[1..5].try_into().unwrap(),
                scroll: row[5..7].try_into().unwrap(),
                port: (row[0] & 2 != 0).then(|| row[7..11].try_into().unwrap()),
                text: list(4, 11),
                pieces: list(8, 13),
                fragments: list(16, 15),
            })
        })
        .collect()
}

fn result(n: i64, browser: bool, seed: u64, bytes: &[u8], dst: &[i32]) -> Result<Frames, String> {
    if n > 0 {
        return Ok(unpack(&dst[..n as usize]));
    }
    let mut message = vec![0; bytes.len() + 128];
    let len = k::lc_captures_diagnostic(n, browser, seed, bytes, dst, &mut message).unwrap();
    message.truncate(usize::try_from(len).unwrap());
    Err(String::from_utf8(message).unwrap())
}

pub fn parse_frames<'a>(
    seed: u64,
    fields: impl Iterator<Item = &'a str>,
) -> Result<Frames, String> {
    let mut bytes = Vec::new();
    let ends: Vec<_> = fields
        .map(|f| {
            bytes.extend_from_slice(f.as_bytes());
            u32::try_from(bytes.len()).unwrap()
        })
        .collect();
    let mut dst = vec![0; 2 + 17 * ends.len() + bytes.len() + 4];
    let n = k::lc_captures_parse_frames(&bytes, &ends, &mut dst).unwrap();
    result(n, false, seed, &bytes, &dst)
}

pub fn frame(bytes: &[u8]) -> Result<Option<Frame>, String> {
    let mut key = vec![0; bytes.len()];
    let mut dst = vec![0; 18 + bytes.len()];
    let n = k::lc_browser_frame(bytes, &mut vec![0; bytes.len()], &mut key, &mut dst).unwrap();
    result(n, true, 0, &key, &dst).map(|mut v| v.pop().unwrap())
}
pub fn render(frames: &Frames, compared: bool) -> String {
    let rows = tape(frames);
    let mut bytes = vec![0; rows.len() * 13];
    let n = k::lc_captures_render_frames(&rows, compared, &mut bytes).unwrap();
    bytes.truncate(usize::try_from(n).unwrap());
    String::from_utf8(bytes).unwrap()
}
pub fn hex(bytes: &[u8]) -> String {
    let mut dst = vec![0; 32];
    assert!(k::lc_captures_hex(bytes, &mut dst).unwrap());
    String::from_utf8(dst).unwrap()
}
pub fn digest(a: &str, b: Option<&str>, c: &str) -> String {
    let mut dst = vec![0; 32];
    let mut work = vec![0; a.len() + b.unwrap_or_default().len() + c.len() + 2];
    assert!(
        k::lc_captures_digest(
            a.as_bytes(),
            b.unwrap_or_default().as_bytes(),
            c.as_bytes(),
            b.is_some(),
            &mut work,
            &mut dst
        )
        .unwrap()
    );
    String::from_utf8(dst).unwrap()
}
pub fn sample(corpus: crate::ranges::Corpus, set: crate::ranges::Set, rotation: u64) -> Vec<u64> {
    let id = crate::ranges::CORPORA
        .iter()
        .position(|&v| v == corpus)
        .unwrap();
    let mut dst = vec![0; corpus.len() as usize];
    let n = k::lc_captures_sample(id as u32, set as u32, rotation, &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    dst
}

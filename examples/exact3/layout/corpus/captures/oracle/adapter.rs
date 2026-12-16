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

fn batch(seed: u64, bytes: &[u8], ends: &[u32]) -> Result<Frames, String> {
    let mut dst = vec![0; 6 + 17 * ends.len() + bytes.len()];
    let n = k::lc_captures_parse_frames(bytes, ends, &mut dst).unwrap();
    result(n, false, seed, bytes, &dst)
}

// The byte windows may end inside a scalar. Only K decides which bytes
// make up an integer, a list, a field or the detail in an error.
pub(crate) fn window(seed: u64, field: &str, width: usize) -> Result<Option<Frame>, String> {
    let mut state = [0; 10];
    let mut values = [0; 14];
    let mut lists: [Vec<[i32; 4]>; 3] = Default::default();
    let mut scratch = vec![0; 5 * (1 + width / 8)];
    let mut chunks = field.as_bytes().chunks(width);
    loop {
        let bytes = chunks.next().unwrap_or_default();
        let last = chunks.len() == 0;
        let n = k::lc_captures_piece(bytes, last, &mut state, &mut values, &mut scratch).unwrap();
        if n < 0 {
            let mut prefix = [0; 128];
            let size =
                k::lc_captures_diagnostic(n, false, seed, &[], &[0, 0], &mut prefix).unwrap();
            let mut err = String::from_utf8(prefix[..size as usize].to_vec()).unwrap();
            if n == -7 || n == -8 {
                err.push_str(&field[state[3] as usize..state[9] as usize]);
            }
            return Err(err);
        }
        for item in scratch[..n as usize].chunks_exact(5) {
            lists[item[0] as usize].push(item[1..].try_into().unwrap());
        }
        if last {
            break;
        }
    }
    let flags = state[8];
    let [t, i, c] = lists;
    Ok((flags != 0).then(|| Frame {
        rect: values[0..4].try_into().unwrap(),
        scroll: values[4..6].try_into().unwrap(),
        port: (flags & 2 != 0).then(|| values[6..10].try_into().unwrap()),
        text: (flags & 4 != 0).then_some(t),
        pieces: (flags & 8 != 0).then_some(i),
        fragments: (flags & 16 != 0).then_some(c),
    }))
}

pub fn parse_frames<'a>(
    seed: u64,
    fields: impl Iterator<Item = &'a str>,
) -> Result<Frames, String> {
    const WINDOW: usize = 65536;
    let mut bytes = Vec::new();
    let mut ends = Vec::new();
    let mut output = Vec::new();
    for field in fields {
        if ends.len() == 256 || field.len() > WINDOW - bytes.len() {
            if !ends.is_empty() {
                output.extend(batch(seed, &bytes, &ends)?);
                ends.clear();
                bytes.clear();
            }
            if field.len() > WINDOW {
                output.push(window(seed, field, WINDOW)?);
                continue;
            }
        }
        bytes.extend_from_slice(field.as_bytes());
        ends.push(bytes.len() as u32);
    }
    if output.is_empty() {
        return batch(seed, &bytes, &ends);
    }
    if !ends.is_empty() {
        output.extend(batch(seed, &bytes, &ends)?);
    }
    Ok(output)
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

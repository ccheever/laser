use chunks::*;
use std::collections::BTreeMap;

fn render(capacity: usize, mut f: impl FnMut(&mut [u8]) -> i64) -> Result<String, CspError> {
    let mut buf = vec![0; capacity.min(u32::MAX as usize)];
    loop {
        match f(&mut buf) {
            -1 => buf.resize(next_capacity(buf.len()).unwrap(), 0),
            -4 => return Err(CspError::InvalidDigest),
            -5 => return Err(CspError::InvalidFrameOrigin),
            n => {
                buf.truncate(n.try_into().unwrap());
                return Ok(String::from_utf8(buf).unwrap());
            }
        }
    }
}

pub fn digest(bytes: &[u8]) -> String {
    if bytes.len() > PACKED || PACKED == 0 {
        return hash_pages(bytes, true);
    }
    render(256, |d| web_digest(bytes, d).unwrap()).unwrap()
}
pub fn inline_digest(bytes: &[u8]) -> String {
    if bytes.len() > PACKED || PACKED == 0 {
        return hash_pages(bytes, false);
    }
    render(256, |d| web_inline_digest(bytes, d).unwrap()).unwrap()
}

fn diagnostic(rc: i64, file: &str, info: [u32; 3]) -> String {
    render(256, |d| {
        web_chunks_message(rc, file.as_bytes(), info[1], info[2], d).unwrap()
    })
    .unwrap()
}
pub(super) fn inline_scripts(html: &str) -> Result<Vec<&str>, String> {
    if html.len() > PACKED || PACKED == 0 {
        let mut spans = Vec::new();
        script_pages(Some(html.as_bytes()), None, |part| {
            spans.push(std::str::from_utf8(part.unwrap()).unwrap())
        })?;
        return Ok(spans);
    }
    let mut spans = vec![0; 32];
    let mut n = web_inline_scripts(html.as_bytes(), &mut spans).map_err(|e| format!("{e:?}"))?;
    if n == -1 && spans[0] != 0 {
        spans.resize(2 * spans[0] as usize, 0);
        n = web_inline_scripts(html.as_bytes(), &mut spans).map_err(|e| format!("{e:?}"))?;
    }
    if n < 0 {
        return Err(diagnostic(n, "", [0; 3]));
    }
    Ok(spans[..2 * n as usize]
        .chunks_exact(2)
        .map(|p| &html[p[0] as usize..][..p[1] as usize])
        .collect())
}

#[derive(Default)]
struct Table {
    bytes: Vec<u8>,
    rows: Vec<u32>,
}
impl Table {
    fn push(&mut self, data: &[u8]) {
        self.rows.extend([
            u32::try_from(self.bytes.len()).unwrap(),
            u32::try_from(data.len()).unwrap(),
        ]);
        self.bytes.extend_from_slice(data);
    }
    fn words(words: &[&[&str]]) -> Self {
        let mut table = Self::default();
        for group in words {
            for s in *group {
                table.push(s.as_bytes());
            }
        }
        table
    }
}

pub fn build_document_csp(h: &[&str], c: ChunkCapabilities) -> Result<String, CspError> {
    if large(&[h]) {
        return header_pages(0, c, true, false, h, &[], &[]);
    }
    let t = Table::words(&[h]);
    render(256 + t.bytes.len() + 6 * t.rows.len(), |d| {
        web_build_document_csp(
            &t.bytes,
            &t.rows,
            c.links_wasm as u8,
            c.links_verified_workers as u8,
            d,
        )
        .unwrap()
    })
}
pub fn build_document_csp_with_connect(
    h: &[&str],
    c: ChunkCapabilities,
    origins: &[&str],
) -> Result<String, CspError> {
    if large(&[h, origins]) {
        return header_pages(1, c, true, false, h, &[], origins);
    }
    let t = Table::words(&[h, origins]);
    render(256 + t.bytes.len() + 6 * t.rows.len(), |d| {
        web_build_document_csp_with_connect(
            &t.bytes,
            &t.rows,
            h.len() as u32,
            c.links_wasm as u8,
            c.links_verified_workers as u8,
            d,
        )
        .unwrap()
    })
}
pub fn build_document_csp_v2(p: &DocumentCspPolicy) -> Result<String, CspError> {
    if large(&[
        p.inline_script_digests,
        p.inline_style_digests,
        p.frame_origins,
    ]) {
        return header_pages(
            2,
            p.caps,
            p.allow_self_scripts,
            false,
            p.inline_script_digests,
            p.inline_style_digests,
            p.frame_origins,
        );
    }
    let t = Table::words(&[
        p.inline_script_digests,
        p.inline_style_digests,
        p.frame_origins,
    ]);
    render(256 + t.bytes.len() + 6 * t.rows.len(), |d| {
        web_build_document_csp_v2(
            &t.bytes,
            &t.rows,
            p.inline_script_digests.len() as u32,
            p.inline_style_digests.len() as u32,
            p.allow_self_scripts as u8,
            p.caps.links_wasm as u8,
            p.caps.links_verified_workers as u8,
            d,
        )
        .unwrap()
    })
}
pub(crate) fn policies(
    documents: &[String],
    files: &BTreeMap<String, Vec<u8>>,
    map: &ImportMap,
    verified: bool,
    wasm: bool,
) -> Result<serde_json::Value, String> {
    let mut result = serde_json::Map::new();
    let mut t = Table::default();
    let mut first = 0;
    for (i, file) in documents.iter().enumerate() {
        let html = files.get(file);
        let mapping = map.get(file);
        let bytes = file
            .len()
            .saturating_add(html.map_or(0, Vec::len))
            .saturating_add(mapping.map_or(0, |(_, digest)| digest.len()));
        // Flush in input order before narrowing offsets. One large row can
        // occupy its own page. Empty names still consume descriptor space.
        if i > first && (t.bytes.len().saturating_add(bytes) > PAGE_BYTES || i - first >= PAGE_ROWS)
        {
            publish(&t, &documents[first..i], verified, wasm, &mut result)?;
            t = Table::default();
            first = i;
        }
        if bytes > PACKED || PACKED == 0 {
            let text = document_pages(file, html.map(Vec::as_slice), mapping, verified, wasm)?;
            result.insert(file.clone(), text.into());
            first = i + 1;
            continue;
        }
        t.push(file.as_bytes());
        let Some(html) = html else {
            t.rows.extend([0, 0, 3, 0, 0, 0, 0]);
            continue;
        };
        t.push(html);
        if let Some((r, digest)) = mapping {
            t.rows.extend([
                1,
                r.start.try_into().unwrap_or(u32::MAX),
                r.end.try_into().unwrap_or(u32::MAX),
            ]);
            t.push(digest.as_bytes());
        } else {
            t.rows.extend([0, 0, 0, 0, 0]);
        }
    }
    if first < documents.len() || documents.is_empty() {
        publish(&t, &documents[first..], verified, wasm, &mut result)?;
    }
    Ok(result.into())
}

const PAGE_BYTES: usize = 16 * 1024 * 1024;
const PAGE_ROWS: usize = 65536;

fn publish(
    t: &Table,
    documents: &[String],
    verified: bool,
    wasm: bool,
    result: &mut serde_json::Map<String, serde_json::Value>,
) -> Result<(), String> {
    let mut dst = vec![0; 256 * documents.len().max(1)];
    let mut index = vec![0; 3 * documents.len()];
    let mut info = [0; 3];
    loop {
        let n = web_policies(
            &t.bytes,
            &t.rows,
            verified as u8,
            wasm as u8,
            &mut dst,
            &mut index,
            &mut info,
        )
        .unwrap();
        if n == -1 {
            dst.resize(next_capacity(dst.len()).unwrap(), 0);
            continue;
        }
        if n == -13 {
            panic!("no entry found for key");
        }
        if n == -3 {
            panic!("invalid document range");
        }
        if n < 0 {
            return Err(diagnostic(n, &documents[info[0] as usize], info));
        }
        for entry in index[..3 * n as usize].chunks_exact(3) {
            let text = &dst[entry[1] as usize..][..entry[2] as usize];
            result.insert(
                documents[entry[0] as usize].clone(),
                std::str::from_utf8(text).unwrap().into(),
            );
        }
        return Ok(());
    }
}

// These are transport thresholds. The differential harness can select
// smaller windows to force the same protocol on short oracle inputs.
const WINDOW: usize = 65536;
const PACKED: usize = PAGE_BYTES;

fn large(groups: &[&[&str]]) -> bool {
    let mut budget = PACKED;
    for group in groups {
        for word in *group {
            let Some(left) = budget.checked_sub(word.len().saturating_add(16)) else {
                return true;
            };
            budget = left;
        }
    }
    PACKED == 0
}

fn hash_pages(bytes: &[u8], url: bool) -> String {
    let mut state = [0; 8];
    let mut out = [0; 44];
    let mut at = 0;
    loop {
        let end = bytes.len().min(at + WINDOW);
        let last = end == bytes.len();
        let n = web_chunks_hash_page(
            &bytes[at..end],
            at as u64,
            last as u8,
            url as u8,
            &mut state,
            &mut out,
        )
        .unwrap();
        if last {
            return String::from_utf8(out[..n as usize].to_vec()).unwrap();
        }
        assert_eq!(n, 0);
        at = end;
    }
}

fn fragment(text: &[u8], at: usize, limit: usize) -> &[u8] {
    &text[at..text.len().min(at + limit)]
}

fn header_pages(
    mode: u8,
    c: ChunkCapabilities,
    allow: bool,
    verified: bool,
    scripts: &[&str],
    styles: &[&str],
    origins: &[&str],
) -> Result<String, CspError> {
    let flags = c.links_wasm as u8
        | (c.links_verified_workers as u8) << 1
        | (allow as u8) << 2
        | (verified as u8) << 3;
    let mut state = [0u64; 6];
    let mut slots = vec![
        0u64;
        if mode == 1 && origins.len() < u32::MAX as usize / 2 {
            2 * origins.len() + 1
        } else {
            0
        }
    ];
    let mut result = Vec::new();
    let mut page = vec![0; WINDOW.max(512) + 1];
    loop {
        let group = match state[0] {
            1 => scripts,
            2 => styles,
            3..=6 => origins,
            7 => break,
            _ => &[],
        };
        let word = group
            .get(state[1] as usize)
            .copied()
            .unwrap_or("")
            .as_bytes();
        let other = if state[0] == 5 {
            origins[state[3] as usize].as_bytes()
        } else {
            &[]
        };
        let offset = state[2] as usize;
        let limit = if state[0] == 3 {
            WINDOW.max(264)
        } else {
            WINDOW
        };
        let n = web_chunks_header(
            mode,
            flags,
            scripts.len() as u64,
            styles.len() as u64,
            origins.len() as u64,
            fragment(word, offset, limit),
            fragment(other, offset.min(other.len()), limit),
            word.len() as u64,
            other.len() as u64,
            &mut state,
            &mut slots,
            &mut page,
        )
        .unwrap();
        match n {
            -4 => return Err(CspError::InvalidDigest),
            -5 => return Err(CspError::InvalidFrameOrigin),
            n => result.extend_from_slice(&page[..n as usize]),
        }
    }
    Ok(String::from_utf8(result).unwrap())
}

fn error_pages(code: i64, file: &str, valid: u64, length: u64) -> String {
    let mut result = Vec::new();
    let mut page = vec![0; WINDOW + 128];
    let mut at = 0;
    loop {
        let text = fragment(file.as_bytes(), at, WINDOW);
        let last = at + text.len() == file.len();
        let n = web_chunks_error_page(
            code,
            valid,
            length,
            text,
            (at == 0) as u8,
            last as u8,
            &mut page,
        )
        .unwrap();
        result.extend_from_slice(&page[..n as usize]);
        if last {
            return String::from_utf8(result).unwrap();
        }
        at += text.len();
    }
}

type Mapping = (std::ops::Range<usize>, String);

// K requests byte windows, including revisits and overlapping ranges.
// Import-map and script spans are yielded in the order selected by K.
fn script_pages<'a>(
    input: Option<&'a [u8]>,
    mapping: Option<&'a Mapping>,
    mut emit: impl FnMut(Option<&'a [u8]>),
) -> Result<(), String> {
    let html = input.unwrap_or_default();
    let (start, end) = mapping.map_or((0, 0), |(r, _)| (r.start as u64, r.end as u64));
    let mapped = if input.is_none() {
        3
    } else {
        mapping.is_some() as u8
    };
    let mut state = [0u64; 14];
    loop {
        let at = state[0] as usize;
        let bytes = &html[at..(state[1] as usize).min(at + WINDOW)];
        match web_chunks_html(bytes, html.len() as u64, start, end, mapped, &mut state).unwrap() {
            0 => return Ok(()),
            1 => continue,
            2 => emit(Some(&html[state[12] as usize..state[13] as usize])),
            3 => emit(None),
            -13 => panic!("no entry found for key"),
            -3 => panic!("invalid document range"),
            code => return Err(error_pages(code, "", state[12], state[13])),
        }
    }
}

fn document_pages(
    file: &str,
    html: Option<&[u8]>,
    map: Option<&Mapping>,
    verified: bool,
    wasm: bool,
) -> Result<String, String> {
    use std::borrow::Cow;
    let mut hashes = Vec::new();
    script_pages(html, map, |part| {
        hashes.push(match part {
            Some(script) => Cow::Owned(hash_pages(script, false)),
            None => Cow::Borrowed(map.unwrap().1.as_str()),
        })
    })?;
    let words: Vec<&str> = hashes.iter().map(|v| v.as_ref()).collect();
    let caps = ChunkCapabilities {
        links_wasm: wasm,
        ..Default::default()
    };
    header_pages(3, caps, true, verified, &words, &[], &[]).map_err(|_| error_pages(-4, file, 0, 0))
}

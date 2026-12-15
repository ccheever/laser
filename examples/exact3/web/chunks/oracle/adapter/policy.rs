use chunks::*;
use std::collections::BTreeMap;

fn render(mut f: impl FnMut(&mut [u8]) -> i64) -> Result<String, CspError> {
    let mut buf = vec![0; 256];
    loop {
        match f(&mut buf) {
            -1 => buf.resize(buf.len() * 2, 0),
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
    render(|d| web_digest(bytes, d).unwrap()).unwrap()
}
pub fn inline_digest(bytes: &[u8]) -> String {
    render(|d| web_inline_digest(bytes, d).unwrap()).unwrap()
}

fn diagnostic(rc: i64, file: &str, info: [u32; 3]) -> String {
    render(|d| web_chunks_message(rc, file.as_bytes(), info[1], info[2], d).unwrap()).unwrap()
}
pub(super) fn inline_scripts(html: &str) -> Result<Vec<&str>, String> {
    let mut spans = vec![0; html.len()];
    let n = web_inline_scripts(html.as_bytes(), &mut spans).unwrap();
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
    let t = Table::words(&[h]);
    render(|d| {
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
    let t = Table::words(&[h, origins]);
    render(|d| {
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
    let t = Table::words(&[
        p.inline_script_digests,
        p.inline_style_digests,
        p.frame_origins,
    ]);
    render(|d| {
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
    let mut t = Table::default();
    for file in documents {
        t.push(file.as_bytes());
        let Some(html) = files.get(file) else {
            // K decides whether an earlier document has already failed.
            t.rows.extend([0, 0, 3, 0, 0, 0, 0]);
            continue;
        };
        t.push(html);
        if let Some((r, digest)) = map.get(file) {
            t.rows
                .extend([1, r.start.try_into().unwrap_or(u32::MAX), r.end.try_into().unwrap_or(u32::MAX)]);
            t.push(digest.as_bytes());
        } else {
            t.rows.extend([0, 0, 0, 0, 0]);
        }
    }
    let mut dst = vec![0; 256];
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
            dst.resize(dst.len() * 2, 0);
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
        let mut result = serde_json::Map::new();
        for entry in index[..3 * n as usize].chunks_exact(3) {
            let text = &dst[entry[1] as usize..][..entry[2] as usize];
            result.insert(
                documents[entry[0] as usize].clone(),
                std::str::from_utf8(text).unwrap().into(),
            );
        }
        return Ok(result.into());
    }
}

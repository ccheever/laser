use crate::k::*;

impl ExlsManifest {
    pub fn has_route_guards(&self) -> bool {
        loader_flag(self.flags.into(), 1).unwrap()
    }
    pub fn has_route_dependent(&self) -> bool {
        loader_flag(self.flags.into(), 2).unwrap()
    }
}
pub fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let mut dst = [0; 32];
    assert_eq!(loader_sha256_bytes(data, &mut dst).unwrap(), 32);
    dst
}
pub fn sha256_prefix_8(data: &[u8]) -> [u8; 8] {
    loader_sha256_prefix_8(data).unwrap().to_le_bytes()
}
#[cfg(test)]
pub(crate) fn is_allowed_url(url: &str, clear: bool) -> bool {
    loader_allowed_url(url.as_bytes(), clear).unwrap()
}
fn refusal(tag: u32, s: &[u8], m: &[u32]) -> String {
    let n = m[2];
    let name = || std::str::from_utf8(&s[n as usize..n as usize + m[3] as usize]).unwrap();
    match tag {
        1 => "exls.header: manifest shorter than 17-byte header".into(),
        2 => format!("exls.size: {n} bytes exceeds cap 65536"),
        3 => "exls.magic: invalid magic header (expected EXLS)".into(),
        4 => format!("exls.version: unsupported version {n}"),
        5 => format!("exls.flags: unknown flag bits 0x{n:04x}"),
        6 => "exls.plan-digest: manifest does not match active plan".into(),
        7 => format!("exls.rows: {n} exceeds cap 8"),
        8 => "exls.headers: truncated count".into(),
        9 => format!("exls.headers: count {n} exceeds cap 16"),
        10 => "exls.str: truncated length".into(),
        11 => "exls.str: truncated string".into(),
        12 => "exls.body: truncated length".into(),
        13 => format!("exls.body: {n} bytes exceeds cap 32768"),
        14 => "exls.body: truncated payload".into(),
        15 => format!("exls.method: unsupported method {:?}", name()),
        16 => format!("exls.url: refused url {:?}", name()),
        17 => format!("exls.headers: {n} exceeds cap 16"),
        18 => format!("exls.header-name: invalid token {:?}", name()),
        19 => format!(
            "exls.header-value: CR/LF/NUL refused in header {:?}",
            name()
        ),
        20 => format!("exls.header-forbidden: {:?}", name()),
        21 => "exls.str: invalid UTF-8".into(),
        22 => format!("exls.trailing: {n} unexpected trailing bytes"),
        24 => "exls.str: string length exceeds u16".into(),
        _ => "exls: insufficient space".into(),
    }
}
pub fn encode(manifest: &ExlsManifest) -> Result<Vec<u8>, String> {
    let mut m = vec![
        manifest.flags as u32,
        manifest.pre_url_rows.len() as u32,
        0,
        0,
    ];
    let mut s = vec![];
    for row in &manifest.pre_url_rows {
        m.push(row.headers.len() as u32);
        let mut push = |b: &[u8]| {
            m.extend([s.len() as u32, b.len() as u32]);
            s.extend(b);
        };
        push(row.method.as_bytes());
        push(row.url.as_bytes());
        for (k, v) in &row.headers {
            push(k.as_bytes());
            push(v.as_bytes());
        }
        push(&row.body);
    }
    let mut dst = vec![0; EXLS_MAX_BYTES];
    let status = loader_encode(
        &s,
        u64::from_le_bytes(manifest.plan_sha256_prefix),
        &mut m,
        &mut dst,
    )
    .unwrap();
    if status != 0 {
        return Err(refusal(status, &s, &m));
    }
    dst.truncate(m[2] as usize);
    Ok(dst)
}
pub fn decode(bytes: &[u8], expected: Option<&[u8]>, clear: bool) -> Result<ExlsManifest, String> {
    let mut m = [0; 572];
    let status = loader_decode(
        bytes,
        expected.unwrap_or_default(),
        expected.is_some(),
        clear,
        &mut m,
    )
    .unwrap();
    if status != 0 {
        return Err(refusal(status, bytes, &m));
    }
    let mut p = 4;
    let mut rows = vec![];
    for _ in 0..m[1] {
        let n = m[p];
        p += 1;
        let mut field = || {
            let a = m[p] as usize;
            let b = a + m[p + 1] as usize;
            p += 2;
            &bytes[a..b]
        };
        let mut text = || std::str::from_utf8(field()).unwrap().to_owned();
        let method = text();
        let url = text();
        let headers = (0..n).map(|_| (text(), text())).collect();
        rows.push(ExlsRow {
            method,
            url,
            headers,
            body: field().to_vec(),
        });
    }
    Ok(ExlsManifest {
        flags: m[0] as u16,
        plan_sha256_prefix: bytes[8..16].try_into().unwrap(),
        pre_url_rows: rows,
    })
}
pub fn encode_for_plan(bytes: &[u8]) -> Option<Vec<u8>> {
    let (flags, rows) = crate::launch::collect(bytes, "/", true)?;
    let pre_url_rows = rows
        .into_iter()
        .map(|r| ExlsRow {
            method: r.method,
            url: r.url,
            headers: r.headers,
            body: r.body,
        })
        .collect();
    encode(&ExlsManifest {
        flags,
        plan_sha256_prefix: sha256_prefix_8(bytes),
        pre_url_rows,
    })
    .ok()
}

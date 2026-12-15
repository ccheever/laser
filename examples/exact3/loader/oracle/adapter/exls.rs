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
    let quoted = if matches!(tag, 15 | 16 | 18 | 19 | 20) {
        let start = m[2] as usize;
        let name = &s[start..start + m[3] as usize];
        let mut bytes = vec![0; 6 * name.len() + 2];
        let n = loader_debug(name, 0, &mut bytes).unwrap();
        bytes.truncate(n as usize);
        String::from_utf8(bytes).unwrap()
    } else {
        String::new()
    };
    diagnostic(tag, m[2].into(), &quoted)
}
fn diagnostic(tag: u32, n: u64, quoted: &str) -> String {
    let mut dst = vec![0; 96 + quoted.len()];
    let len = loader_exls_message(tag, n, quoted.as_bytes(), &mut dst).unwrap();
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}
fn checked(op: u32, n: usize) -> Result<u32, String> {
    let status = loader_exls_limit(op, n as u64).unwrap();
    if status != 0 {
        return Err(diagnostic(status, n as u64, ""));
    }
    u32::try_from(n).map_err(|_| diagnostic(23, 0, ""))
}
pub fn encode(manifest: &ExlsManifest) -> Result<Vec<u8>, String> {
    let mut m = vec![
        manifest.flags as u32,
        checked(2, manifest.pre_url_rows.len())?,
        0,
        0,
    ];
    let mut s = vec![];
    for row in &manifest.pre_url_rows {
        m.push(checked(3, row.headers.len())?);
        let mut push = |b: &[u8]| -> Result<(), String> {
            checked(3, s.len() + b.len())?;
            m.extend([
                u32::try_from(s.len()).expect("length exceeds K slice width"),
                u32::try_from(b.len()).expect("length exceeds K slice width"),
            ]);
            s.extend(b);
            Ok(())
        };
        push(row.method.as_bytes())?;
        push(row.url.as_bytes())?;
        for (k, v) in &row.headers {
            push(k.as_bytes())?;
            push(v.as_bytes())?;
        }
        push(&row.body)?;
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
    checked(1, bytes.len())?;
    checked(3, expected.unwrap_or_default().len())?;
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
        flags: u16::try_from(m[0]).map_err(|_| "invalid flags")?,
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

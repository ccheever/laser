use crate::{ffi::*, Grant, GrantSet, Operation, Origin, PathPrefix};
fn schemes() -> Vec<String> {
    ["", "http", "https", "ws", "wss", "ftp"]
        .map(str::to_owned)
        .to_vec()
}
fn table(set: &GrantSet) -> (Vec<u32>, Vec<u8>) {
    crate::subsumes::encode(set.iter(), &mut schemes())
}
fn path(text: &str) -> PathPrefix {
    let (ns, rest) = text.split_once('/').unwrap();
    let parts = rest.split_terminator('/').map(str::to_owned).collect();
    if ns.len() == 2 && ns.ends_with(':') {
        return PathPrefix(
            crate::WindowsPath {
                drive: ns.as_bytes()[0],
                parts,
            }
            .grant_components(),
        );
    }
    PathPrefix(std::iter::once(ns.to_owned()).chain(parts).collect())
}
pub fn raw(p: &PathPrefix) -> String {
    let ns = p.0[0]
        .strip_prefix("win:")
        .map(|x| format!("{x}:"))
        .unwrap_or_else(|| p.0[0].clone());
    format!("{ns}/{}", p.0[1..].join("/"))
}
pub fn prefix(text: &str) -> Option<PathPrefix> {
    let mut v = vec![0; text.len()];
    let n = gr_path(text.as_bytes(), &mut v).unwrap();
    (n != u32::MAX).then(|| path(std::str::from_utf8(&v[..n as usize]).unwrap()))
}
pub fn display(p: &PathPrefix) -> String {
    let s = raw(p);
    let mut buf = vec![0; 6 * s.len() + 2];
    let n = gr_display(s.as_bytes(), &mut buf).unwrap();
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}
pub fn parse(spec: &str) -> Result<GrantSet, String> {
    let mut rows = vec![0; 8 * (spec.lines().count() + 1)];
    let mut text = vec![0; 8 * spec.len() + 64];
    let mut err = vec![0; spec.len() * 4 + 1024];
    let v = gr_parse(
        spec.as_bytes(),
        &mut rows,
        &mut text,
        &mut vec![0; spec.len()],
        &mut err,
    )
    .unwrap();
    if v >> 32 != 0 {
        assert_ne!(v >> 32, u32::MAX as u64);
        err.truncate((v >> 32) as usize);
        return Err(String::from_utf8(err).unwrap());
    }
    Ok(grants(&rows[..v as usize * 8], &text))
}
pub(crate) fn grants(rows: &[u32], text: &[u8]) -> GrantSet {
    use crate::{FetchTarget, HttpMethod};
    let scheme = schemes();
    let grants = rows
        .chunks_exact(8)
        .map(|r| {
            let s = std::str::from_utf8(&text[r[4] as usize..r[5] as usize]).unwrap();
            let origin = || Origin {
                scheme: scheme[r[2] as usize].clone(),
                host: s.into(),
                port: u16::try_from(r[3]).unwrap(),
            };
            let loopback = r[3] != 0;
            if r[0] == 1 && r[7] != 128 {
                let target = match r[1] {
                    1 => FetchTarget::Origin(origin()),
                    2 => FetchTarget::Subdomains(origin()),
                    3 => FetchTarget::Scheme(scheme[r[2] as usize].clone()),
                    4 => FetchTarget::LocalNetwork { loopback },
                    _ => unreachable!(),
                };
                let methods = HttpMethod::ALL
                    .into_iter()
                    .filter(|m| r[7] & (1 << (*m as u32)) != 0)
                    .collect();
                return Grant::FetchMethods { target, methods };
            }
            match (r[0], r[1]) {
                (1, 1) => Grant::Fetch(origin()),
                (1, 2) => Grant::FetchSubdomains(origin()),
                (1, 3) => Grant::FetchScheme(scheme[r[2] as usize].clone()),
                (1, 4) => Grant::FetchLocalNetwork { loopback },
                (2, 1) => Grant::WebSocket(origin()),
                (2, 2) => Grant::WebSocketSubdomains(origin()),
                (2, 3) => Grant::WebSocketScheme(scheme[r[2] as usize].clone()),
                (2, 4) => Grant::WebSocketLocalNetwork { loopback },
                (3, _) => Grant::FsRead(path(s)),
                (4, _) => Grant::FsWrite(path(s)),
                (5, _) => Grant::EnvRead(s.into()),
                (6, _) => Grant::SqliteOpen(path(s)),
                (7, _) => Grant::SecretKeep(s.into()),
                (8, _) => Grant::StorageKv(s.into()),
                (9, _) => Grant::NativeModule {
                    module: s.into(),
                    ops: (r[7] != 128).then(|| {
                        std::str::from_utf8(&text[r[5] as usize..r[6] as usize])
                            .unwrap()
                            .split(',')
                            .map(str::to_owned)
                            .collect()
                    }),
                },
                _ => unreachable!(),
            }
        })
        .collect();
    GrantSet { grants }
}
pub fn permits(set: &GrantSet, o: &Operation) -> bool {
    use Operation::*;
    let mut ids = schemes();
    let (rows, text) = crate::subsumes::encode(set.iter(), &mut ids);
    let (f, name, op) = match o {
        Fetch { origin } | FetchMethod { origin, .. } => (1, &origin.host, ""),
        WebSocket { origin } => (2, &origin.host, ""),
        FsRead { path } => (3, path, ""),
        FsWrite { path } => (4, path, ""),
        EnvRead { name } => (5, name, ""),
        SqliteOpen { path } => (6, path, ""),
        SecretKeep { name } => (7, name, ""),
        StorageKv { scope } => (8, scope, ""),
        NativeModule { module, op } => (9, module, op.as_str()),
    };
    let (scheme, port) = match o {
        Fetch { origin } | FetchMethod { origin, .. } | WebSocket { origin } => (
            ids.iter()
                .position(|s| *s == origin.scheme)
                .unwrap_or(ids.len())
                .try_into()
                .expect("scheme table exceeds u32"),
            origin.port as u32,
        ),
        _ => (0, 0),
    };
    let method = match o {
        FetchMethod { method, .. } => *method as u32 + 1,
        _ => 0,
    };
    gr_permit_rows(
        &rows,
        &text,
        f,
        scheme,
        port,
        method,
        name.as_bytes(),
        op.as_bytes(),
        &mut vec![0; name.len()],
    )
    .unwrap()
}
pub fn projection(set: &GrantSet, f: u32) -> Vec<&str> {
    let (rows, text) = table(set);
    let values: Vec<_> = set.iter().collect();
    let mut i = 0;
    let mut out = Vec::new();
    loop {
        i = gr_next(&rows, &text, f, i).unwrap();
        if i == u32::MAX {
            break;
        }
        match values[i as usize] {
            Grant::EnvRead(s) | Grant::StorageKv(s) | Grant::SecretKeep(s) => out.push(s.as_str()),
            _ => unreachable!(),
        }
        i += 1;
    }
    out
}
pub fn map(set: &GrantSet, resolve: impl Fn(&str) -> String) -> GrantSet {
    let (rows, text) = table(set);
    let mut values: Vec<_> = set.iter().cloned().collect();
    let mut i = 0;
    loop {
        i = gr_next(&rows, &text, 0, i).unwrap();
        if i == u32::MAX {
            break;
        }
        let r = &rows[8 * i as usize..];
        let real = resolve(std::str::from_utf8(&text[r[4] as usize..r[5] as usize]).unwrap());
        let mut buf = vec![0; real.len() + text.len()];
        let n = gr_realized(&rows, &text, i, real.as_bytes(), &mut buf).unwrap();
        let p = path(std::str::from_utf8(&buf[..n as usize]).unwrap());
        values[i as usize] = match r[0] {
            3 => Grant::FsRead(p),
            4 => Grant::FsWrite(p),
            6 => Grant::SqliteOpen(p),
            _ => unreachable!(),
        };
        i += 1;
    }
    values.into_iter().fold(GrantSet::none(), GrantSet::with)
}
pub fn origin(url: &str) -> Result<Origin, String> {
    let mut b = vec![0; url.len() * 8 + 256];
    let n = gr_origin_text(
        url.as_bytes(),
        &mut vec![0; b.len()],
        &mut b,
        &mut vec![0; url.len()],
    )
    .unwrap();
    if n >> 32 != 0 {
        b.truncate((n >> 32) as usize);
        return Err(String::from_utf8(b).unwrap());
    }
    b.truncate(n as usize);
    let s = String::from_utf8(b).unwrap();
    let (scheme, tail) = s.split_once("://").unwrap();
    let (host, port) = tail.rsplit_once(':').unwrap();
    Ok(Origin {
        scheme: scheme.into(),
        host: host.into(),
        port: port.parse().unwrap(),
    })
}
pub fn lower(s: &str) -> String {
    let mut b = s.as_bytes().to_vec();
    base_ascii(&mut b, false).unwrap();
    String::from_utf8(b).unwrap()
}
pub fn method(m: crate::HttpMethod) -> &'static str {
    static TABLE: std::sync::OnceLock<[String; 7]> = std::sync::OnceLock::new();
    &TABLE.get_or_init(|| {
        crate::HttpMethod::ALL.map(|x| {
            let mut b = vec![0; 8];
            let n = gr_method_word(x as u32 + 1, &mut b, 0).unwrap();
            b.truncate(n as usize);
            String::from_utf8(b).unwrap()
        })
    })[m as usize]
}
pub fn namespace(cap: &str, p: &PathPrefix) -> Result<(), String> {
    let mut b = vec![0; cap.len() + 128];
    let n = gr_namespace_error(cap.as_bytes(), raw(p).as_bytes(), &mut b).unwrap();
    b.truncate(n as usize);
    if n == 0 {
        Ok(())
    } else {
        Err(String::from_utf8(b).unwrap())
    }
}
pub fn row(g: &Grant, mode: u32) -> String {
    let (r, t) = crate::subsumes::encode(std::iter::once(g), &mut schemes());
    let mut b = vec![0; t.len() * 6 + 256];
    let n = gr_row_text(&r, &t, 0, mode, &mut b).unwrap();
    assert_ne!(n, u32::MAX);
    b.truncate(n as usize);
    String::from_utf8(b).unwrap()
}
pub fn family(g: &Grant) -> &'static str {
    static NAMES: [std::sync::OnceLock<String>; 9] = [const { std::sync::OnceLock::new() }; 9];
    let (r, _) = crate::subsumes::encode(std::iter::once(g), &mut schemes());
    NAMES[r[0] as usize - 1].get_or_init(|| row(g, 2))
}
pub fn insert(set: &mut GrantSet, grant: Grant) {
    let (r, t) = crate::subsumes::encode(set.iter().chain(std::iter::once(&grant)), &mut schemes());
    let slot = gr_position(&r, &t).unwrap();
    if slot != u32::MAX {
        set.grants.insert(slot as usize, grant);
    }
}
impl std::fmt::Debug for GrantSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        struct Items<'a>(&'a [Grant]);
        impl std::fmt::Debug for Items<'_> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_set().entries(self.0).finish()
            }
        }
        f.debug_struct("GrantSet")
            .field("grants", &Items(&self.grants))
            .finish()
    }
}

#[cfg(test)]
use crate::is_local_network;
use crate::{ffi::*, FetchTarget, Grant, GrantSet, HttpMethod, Origin};
pub(crate) fn host_has_empty_label(h: &str) -> bool {
    gr_empty_label(h.as_bytes()).unwrap()
}
pub(crate) fn host_strictly_under(h: &str, s: &str) -> bool {
    gr_under(h.as_bytes(), s.as_bytes()).unwrap()
}

// Intern unknown schemes in a shared per-call dictionary. K compares IDs.
pub(crate) fn encode<'a>(
    items: impl Iterator<Item = &'a Grant>,
    schemes: &mut Vec<String>,
) -> (Vec<u32>, Vec<u8>) {
    let mut rows = Vec::new();
    let mut bytes = Vec::new();
    for g in items {
        use Grant::*;
        let mut mask = 128;
        let mut ops = String::new();
        let mut target = None;
        let (f, name) = match g {
            Fetch(o) | WebSocket(o) => {
                target = Some(FetchTarget::Origin(o.clone()));
                (if matches!(g, Fetch(_)) { 1 } else { 2 }, String::new())
            }
            FetchSubdomains(o) | WebSocketSubdomains(o) => {
                target = Some(FetchTarget::Subdomains(o.clone()));
                (
                    if matches!(g, FetchSubdomains(_)) {
                        1
                    } else {
                        2
                    },
                    String::new(),
                )
            }
            FetchScheme(s) | WebSocketScheme(s) => {
                target = Some(FetchTarget::Scheme(s.clone()));
                (
                    if matches!(g, FetchScheme(_)) { 1 } else { 2 },
                    String::new(),
                )
            }
            FetchLocalNetwork { loopback } | WebSocketLocalNetwork { loopback } => {
                target = Some(FetchTarget::LocalNetwork {
                    loopback: *loopback,
                });
                (
                    if matches!(g, FetchLocalNetwork { .. }) {
                        1
                    } else {
                        2
                    },
                    String::new(),
                )
            }
            FetchMethods { target: t, methods } => {
                target = Some(t.clone());
                mask = methods.iter().fold(0, |m, k| m | (1 << (*k as u32)));
                (1, String::new())
            }
            FsRead(p) | FsWrite(p) | SqliteOpen(p) => {
                let f = match g {
                    FsRead(_) => 3,
                    FsWrite(_) => 4,
                    _ => 6,
                };
                let parts = p.components();
                let ns = parts[0]
                    .strip_prefix("win:")
                    .map(|x| format!("{x}:"))
                    .unwrap_or_else(|| parts[0].clone());
                (f, format!("{ns}/{}", parts[1..].join("/")))
            }
            EnvRead(s) => (5, s.clone()),
            SecretKeep(s) => (7, s.clone()),
            StorageKv(s) => (8, s.clone()),
            NativeModule {
                module,
                ops: values,
            } => {
                if let Some(set) = values {
                    mask = 256;
                    for op in set {
                        use std::fmt::Write;
                        write!(
                            ops,
                            "{:08x}{op}",
                            u32::try_from(op.len()).expect("operation too long")
                        )
                        .unwrap();
                    }
                }
                (9, module.clone())
            }
        };
        let (kind, scheme, port, text) = match target {
            Some(FetchTarget::Origin(o)) => (1, o.scheme, o.port, o.host),
            Some(FetchTarget::Subdomains(o)) => (2, o.scheme, o.port, o.host),
            Some(FetchTarget::Scheme(s)) => (3, s, 0, name),
            Some(FetchTarget::LocalNetwork { loopback }) => {
                (4, String::new(), u16::from(loopback), name)
            }
            None => (0, String::new(), 0, name),
        };
        let id = schemes
            .iter()
            .position(|s| *s == scheme)
            .unwrap_or_else(|| {
                schemes.push(scheme);
                schemes.len() - 1
            });
        let a = bytes.len();
        bytes.extend(text.bytes());
        let b = bytes.len();
        if f <= 2 && id >= 6 {
            bytes.extend(schemes[id].bytes());
        }
        bytes.extend(ops.bytes());
        rows.extend([
            f,
            kind,
            u32::try_from(id).expect("grant table exceeds u32"),
            port.into(),
            u32::try_from(a).expect("grant table exceeds u32"),
            u32::try_from(b).expect("grant table exceeds u32"),
            u32::try_from(bytes.len()).expect("grant table exceeds u32"),
            mask,
        ]);
    }
    (rows, bytes)
}
fn compare<'a>(
    w: impl Iterator<Item = &'a Grant>,
    n: impl Iterator<Item = &'a Grant>,
    single: bool,
) -> bool {
    let mut schemes = ["", "http", "https", "ws", "wss", "ftp"]
        .map(str::to_owned)
        .to_vec();
    let (wr, wt) = encode(w, &mut schemes);
    let (nr, nt) = encode(n, &mut schemes);
    gr_compare(&wr, &nr, &wt, &nt, single).unwrap()
}
pub fn grant_subsumes(w: &Grant, n: &Grant) -> bool {
    compare(std::iter::once(w), std::iter::once(n), true)
}
pub fn set_subsumes_grant(w: &GrantSet, n: &Grant) -> bool {
    compare(w.iter(), std::iter::once(n), false)
}
pub fn grant_set_subsumes(w: &GrantSet, n: &GrantSet) -> bool {
    compare(w.iter(), n.iter(), false)
}
pub fn fetch_target_subsumes(w: &FetchTarget, n: &FetchTarget) -> bool {
    let grant = |t: &FetchTarget| Grant::FetchMethods {
        target: t.clone(),
        methods: [HttpMethod::Get].into(),
    };
    grant_subsumes(&grant(w), &grant(n))
}
pub fn origin_covered_by_subdomains(o: &Origin, s: &Origin) -> bool {
    grant_subsumes(&Grant::FetchSubdomains(s.clone()), &Grant::Fetch(o.clone()))
}

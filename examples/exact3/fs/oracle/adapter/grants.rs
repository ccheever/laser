use super::*;
use exact_grants::{FetchTarget, Operation, PathPrefix};
pub(super) fn spelling(p: &PathPrefix) -> String {
    let mut text = Vec::new();
    let mut ends = Vec::new();
    for component in p.components() {
        text.extend_from_slice(component.as_bytes());
        ends.push(text.len() as u32);
    }
    let mut dst = vec![0; text.len() + ends.len() + 1];
    let n = efs_grant_spelling(&text, &ends, &mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
pub fn admit(g: &GrantSet, op: &Operation) -> Answer<()> {
    let mut schemes = vec!["http", "https", "ws", "wss", "ftp"]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let mut scheme = |s: &str| {
        let id = schemes.iter().position(|k| *k == s);
        match id {
            Some(i) => i as u32 + 1,
            None => {
                schemes.push(s.to_string());
                schemes.len() as u32
            }
        }
    };
    let (family, req, origin, method, operation) = match op {
        Operation::Fetch { origin } => (1, &origin.host, Some(origin), 0, ""),
        Operation::FetchMethod { origin, method } => {
            (1, &origin.host, Some(origin), *method as u32 + 1, "")
        }
        Operation::WebSocket { origin } => (2, &origin.host, Some(origin), 0, ""),
        Operation::FsRead { path } => (3, path, None, 0, ""),
        Operation::FsWrite { path } => (4, path, None, 0, ""),
        Operation::EnvRead { name } => (5, name, None, 0, ""),
        Operation::SqliteOpen { path } => (6, path, None, 0, ""),
        Operation::SecretKeep { name } => (7, name, None, 0, ""),
        Operation::StorageKv { scope } => (8, scope, None, 0, ""),
        Operation::NativeModule { module, op } => (9, module, None, 0, op.as_str()),
    };
    let mut rows = Vec::new();
    let mut text = Vec::new();
    let mut row = |f, kind, proto: &str, port, name: &str, verb: &str, mask| {
        let a = text.len() as u32;
        text.extend(name.as_bytes());
        let b = text.len() as u32;
        text.extend(verb.as_bytes());
        rows.extend([f, kind, scheme(proto), port, a, b, text.len() as u32, mask]);
    };
    for grant in g.iter() {
        use Grant::*;
        match grant {
            Fetch(o) => row(1, 1, &o.scheme, o.port as u32, &o.host, "", 128),
            FetchSubdomains(o) => row(1, 2, &o.scheme, o.port as u32, &o.host, "", 128),
            FetchScheme(s) => row(1, 3, s, 0, "", "", 128),
            FetchLocalNetwork { loopback } => row(1, 4, "", *loopback as u32, "", "", 128),
            WebSocket(o) => row(2, 1, &o.scheme, o.port as u32, &o.host, "", 128),
            WebSocketSubdomains(o) => row(2, 2, &o.scheme, o.port as u32, &o.host, "", 128),
            WebSocketScheme(s) => row(2, 3, s, 0, "", "", 128),
            WebSocketLocalNetwork { loopback } => row(2, 4, "", *loopback as u32, "", "", 128),
            FetchMethods { target, methods } => {
                let mask = methods.iter().fold(0, |m, h| m | (1 << (*h as u32)));
                match target {
                    FetchTarget::Origin(o) => {
                        row(1, 1, &o.scheme, o.port as u32, &o.host, "", mask)
                    }
                    FetchTarget::Subdomains(o) => {
                        row(1, 2, &o.scheme, o.port as u32, &o.host, "", mask)
                    }
                    FetchTarget::Scheme(s) => row(1, 3, s, 0, "", "", mask),
                    FetchTarget::LocalNetwork { loopback } => {
                        row(1, 4, "", *loopback as u32, "", "", mask)
                    }
                }
            }
            FsRead(p) => row(3, 0, "", 0, &spelling(p), "", 128),
            FsWrite(p) => row(4, 0, "", 0, &spelling(p), "", 128),
            EnvRead(n) => row(5, 0, "", 0, n, "", 128),
            SqliteOpen(p) => row(6, 0, "", 0, &spelling(p), "", 128),
            SecretKeep(n) => row(7, 0, "", 0, n, "", 128),
            StorageKv(n) => row(8, 0, "", 0, n, "", 128),
            NativeModule { module, ops: None } => row(9, 0, "", 0, module, "", 128),
            NativeModule {
                module,
                ops: Some(ops),
            } => {
                for v in ops {
                    row(9, 0, "", 0, module, v, 0)
                }
            }
        }
    }
    let (proto, port) = origin.map_or((0, 0), |o| (scheme(&o.scheme), o.port as u32));
    let ok = efs_admit_operation(
        &rows,
        &text,
        family,
        proto,
        port,
        method,
        req.as_bytes(),
        operation.as_bytes(),
        &mut vec![0; req.len()],
    )
    .unwrap();
    let decision = efs_permission_result(family, ok).unwrap();
    if decision == 0 {
        return Ok(());
    }
    Err(FsError::Denied {
        capability: CAPABILITIES[decision as usize],
    })
}
pub(super) const CAPABILITIES: [&str; 10] = [
    "",
    "net.fetch",
    "net.websocket",
    "fs.read",
    "fs.write",
    "env.read",
    "sqlite.open",
    "secret.keep",
    "storage.kv",
    "native.module",
];

use crate::forma_levels::Designs;
use crate::forma_params::AppParams;
include!("fp_packet.rs");

pub(crate) fn diagnostics(app: &AppParams) -> Packet {
    let mut b = Packet::new(3);
    let files = b.strings(&app.files);
    let packages: Vec<_> = app
        .packages
        .iter()
        .map(|p| {
            let home = b.string(&p.home);
            b.tuple(&[p.source_id, home])
        })
        .collect();
    let packages = b.list(&packages);
    let params: Vec<_> = app
        .tokens
        .iter()
        .map(|q| {
            let s = q.param.default_span;
            let id = b.string(&q.identity);
            b.tuple(&[s.line, s.col, s.source_id, id])
        })
        .collect();
    let params = b.list(&params);
    b.put(0, files);
    b.put(1, packages);
    b.put(2, params);
    b
}

pub(crate) fn aliases(token: &str, names: &[(&str, &[String])]) -> Packet {
    let mut b = Packet::new(2);
    let key = b.string(token);
    let rows: Vec<_> = names
        .iter()
        .map(|(name, edges)| {
            let s = b.string(name);
            let edges = b.strings(edges);
            b.tuple(&[s, edges])
        })
        .collect();
    let rows = b.list(&rows);
    b.put(0, key);
    b.put(1, rows);
    b
}

pub(crate) fn pairs(app: &AppParams) -> Vec<u8> {
    let mut data = Vec::new();
    for q in &app.tokens {
        for s in [&q.token, &q.full] {
            data.extend_from_slice(&u32::try_from(s.len()).unwrap().to_le_bytes());
        }
        data.extend_from_slice(q.token.as_bytes());
        data.extend_from_slice(q.full.as_bytes());
    }
    data
}

pub(crate) fn motion(token: &str, aliases: &[String], names: &[String]) -> Packet {
    let mut b = Packet::new(3);
    let key = b.string(token);
    let a = b.strings(aliases);
    let n = b.strings(names);
    b.put(0, key);
    b.put(1, a);
    b.put(2, n);
    b
}

pub(crate) fn icons(
    identity: &str,
    reads: &[(String, Option<String>)],
    params: &[(String, String, String, Option<String>)],
    said: &[String],
) -> Packet {
    let mut b = Packet::new(4);
    let identity = b.string(identity);
    let reads: Vec<_> = reads.iter().map(|(s, _)| b.string(s)).collect();
    let reads = b.list(&reads);
    let ps: Vec<_> = params
        .iter()
        .map(|(id, name, token, _)| {
            let id = b.string(id);
            let name = b.string(name);
            let token = b.string(token);
            b.tuple(&[id, name, token])
        })
        .collect();
    let ps = b.list(&ps);
    let said = b.strings(said);
    b.put(0, identity);
    b.put(1, reads);
    b.put(2, ps);
    b.put(3, said);
    b
}

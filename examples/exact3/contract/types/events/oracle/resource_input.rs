use crate::{Shapes, Ty};
use contract_syntax::{Component, File, MutationDecl, MutationMode, ResourceDecl};
pub fn pair(words: &mut Vec<u32>, pool: &mut String, x: &str) {
    words.push(x.len().try_into().unwrap());
    words.push(pool.len().try_into().unwrap());
    pool.push_str(x);
}
pub fn partition(f: &File) -> (Vec<u32>, String) {
    let mut p = vec![0, f.collections().len() as u32];
    let mut pool = String::new();
    for decl in f.collections() {
        p.push(decl.partition.is_some() as u32);
    }
    if let Some(c) = f.components.first() {
        for r in &c.resources {
            pair(&mut p, &mut pool, &r.source);
        }
    }
    (p, pool)
}
pub fn fields(r: Option<&ResourceDecl>, t: &Ty, s: &Shapes) -> (Vec<u32>, String) {
    let flags = r.map_or(0, |r| {
        (!r.args.is_empty() as u32)
            | ((r.each.is_some() as u32) << 1)
            | ((r.pages.is_some() as u32) << 2)
            | ((r.keep as u32) << 3)
    });
    let rows = match t {
        Ty::Record(n) => s.map.get(n),
        _ => None,
    };
    let mut p = vec![
        if r.is_some() { 2 } else { 3 },
        flags,
        rows.is_some() as u32,
    ];
    let mut pool = String::new();
    for (n, t) in rows.into_iter().flatten() {
        p.push(match t {
            Ty::String => 4,
            Ty::Bool => 5,
            _ => 12,
        });
        pair(&mut p, &mut pool, n);
        pair(&mut p, &mut pool, &t.to_string());
    }
    (p, pool)
}
pub fn mutation(c: &Component, m: &MutationDecl) -> (Vec<u32>, String) {
    let mut p = vec![
        (m.mode == MutationMode::Parallel) as u32,
        m.then.is_some() as u32,
        c.resources.len() as u32,
        0,
    ];
    let mut pool = String::new();
    for r in &c.resources {
        pair(&mut p, &mut pool, &r.name);
    }
    for (name, _) in &m.refreshes {
        pair(&mut p, &mut pool, name);
    }
    (p, pool)
}

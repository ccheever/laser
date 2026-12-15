use super::Collections;
use contract_syntax::{CollectionWrite, Component, File, Span};
use std::collections::BTreeMap;
pub struct Loan<'a> {
    pub p: Vec<u32>,
    pub pool: String,
    pub members: Vec<(Span, usize)>,
    pub writes: Vec<(&'a Span, &'a CollectionWrite)>,
}
fn push(pool: &mut String, s: &str) -> [u32; 2] {
    let start = pool.len() as u32;
    pool.push_str(s);
    [start, s.len() as u32]
}
impl<'a> Loan<'a> {
    pub fn new(f: &'a File) -> Self {
        let writes = f.names.collection_writes().collect::<Vec<_>>();
        let mut p = vec![f.collections().len() as u32, 0, 0, writes.len() as u32, 0];
        let mut members = vec![];
        let mut actions = vec![];
        let mut pool = String::new();
        let mut ids = BTreeMap::new();
        let mut id = |s: Span| {
            let i = ids.len() as u32;
            *ids.entry(s).or_insert(i)
        };
        for (i, c) in f.components.iter().enumerate() {
            let rows = contract_syntax::members::declared(c)
                .map(|(_, _, s)| s)
                .chain(c.tasks.iter().map(|t| t.span))
                .chain(c.sequences.iter().map(|t| t.span));
            for s in rows {
                members.push((s, i));
                p.extend([s.source_id, c.span.source_id]);
            }
            for action in &c.actions {
                actions.extend([id(action.span), 1 + i as u32]);
            }
        }
        p[1] = members.len() as u32;
        p[2] = (actions.len() / 2) as u32;
        p.extend(actions);
        for (&site, w) in &writes {
            p.extend([id(w.action), w.result.is_some() as u32]);
            p.extend(push(&mut pool, w.result.as_ref().map_or("", |(n, _)| n)));
            p.extend(push(&mut pool, &site.to_string()));
        }
        p[4] = ids.len() as u32;
        Self {
            p,
            pool,
            members,
            writes,
        }
    }
}
pub fn names(c: &Component, x: &Collections) -> (Vec<u32>, String, Vec<Span>) {
    let mut pool = String::new();
    let mut p = vec![0];
    let mut sites = vec![];
    for (n, site) in x.results.get(&c.span).into_iter().flatten() {
        p.extend(push(&mut pool, n));
        sites.push(x.writes[site].result.as_ref().unwrap().1);
    }
    p[0] = sites.len() as u32;
    for (n, _, _) in contract_syntax::members::declared(c) {
        p.extend(push(&mut pool, n));
    }
    (p, pool, sites)
}

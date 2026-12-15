use super::Collections;
use contract_syntax::{CollectionOp, Expr, Span};
use std::collections::BTreeMap;
#[derive(Default)]
pub struct Loan {
    pub data: Vec<u32>,
    pub pool: String,
    pub sites: Vec<Span>,
    ids: BTreeMap<Span, u32>,
}
impl Loan {
    fn id(&mut self, at: Span) -> u32 {
        if let Some(&index) = self.ids.get(&at) {
            return index;
        }
        self.sites.push(at);
        let ix = self.sites.len() as u32;
        self.ids.insert(at, ix);
        ix
    }
    fn name(&mut self, n: &str) -> [u32; 2] {
        let pos = self.pool.len() as u32;
        self.pool.push_str(n);
        [pos, n.len() as u32]
    }
    pub fn new(x: &Collections, mode: u32, at: Span) -> Self {
        let mut v = Self::default();
        let query = v.id(at);
        v.data.extend([
            mode,
            at.source_id,
            at.line,
            query,
            x.declarations.len() as u32,
            x.owners.len() as u32,
            x.results.values().map(|r| r.len() as u32).sum(),
            x.component_spans.len() as u32,
            x.writes.len() as u32,
        ]);
        for d in &x.declarations {
            let n = v.name(&d.name);
            let id = v.id(d.span);
            v.data
                .extend([n[0], n[1], d.span.source_id, id, d.served.is_some() as u32]);
        }
        for (&(src, line), &c) in &x.owners {
            let id = v.id(c);
            v.data.extend([src, line, id])
        }
        for (&owner, results) in &x.results {
            let id = v.id(owner);
            for (name, &site) in results {
                let n = v.name(name);
                let result = v.id(site);
                v.data.extend([id, n[0], n[1], site.source_id, result])
            }
        }
        for (name, &owner) in &x.component_spans {
            let n = v.name(name);
            let id = v.id(owner);
            v.data.extend([n[0], n[1], id]);
        }
        for (&site, w) in &x.writes {
            let id = v.id(site);
            let op = operation(w.op);
            let n = v.name(&w.target);
            v.data.extend([
                id,
                op,
                w.result.is_some() as u32,
                w.target_span.source_id,
                n[0],
                n[1],
            ]);
        }
        v
    }
    pub fn code(&self, s: Span) -> u32 {
        self.ids[&s]
    }
}
pub fn operation(op: CollectionOp) -> u32 {
    match op {
        CollectionOp::Add => 1,
        CollectionOp::Put => 2,
        CollectionOp::Set => 3,
        CollectionOp::Remove => 4,
    }
}
pub fn member(expr: &Expr) -> (u32, Span, &str, &str) {
    if let Expr::Member(obj, name, _) = expr {
        if let Expr::Ident(key, at) = obj.as_ref() {
            return (5, *at, key, name);
        }
        return (6, obj.span(), "", name);
    }
    (7, expr.span(), "", "")
}

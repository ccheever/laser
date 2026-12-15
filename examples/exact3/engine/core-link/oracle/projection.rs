use exact_plan::Plan;
use std::collections::BTreeSet;

#[derive(Default)]
pub(crate) struct Query {
    pub a: Vec<u32>,
    pub text: Vec<u8>,
}

pub(crate) fn size(n: usize) -> u32 {
    n.try_into().expect("display table exceeds u32")
}

impl Query {
    pub fn push(&mut self, s: &str) -> u32 {
        self.text.extend_from_slice(s.as_bytes());
        size(self.text.len())
    }

    pub fn tier2(p: &Plan, skip: &BTreeSet<u32>) -> Self {
        let mut q = Self::default();
        q.a.extend([size(p.strings.len()), size(p.nodes.len()), 0]);
        for s in p.strings.iter() {
            let end = q.push(s);
            q.a.push(end);
        }
        for (i, node) in p.nodes.iter().enumerate() {
            q.a.extend([
                node.node_type.into(),
                skip.contains(&size(i)) as u32,
                node.bindings.len,
            ]);
            for id in node.bindings.iter() {
                let b = p.binding(id);
                let at = size(q.text.len());
                q.text.extend_from_slice(p.code(b.expr));
                q.a.extend([b.kind as u32, b.id.into(), at, size(q.text.len())]);
            }
        }
        q
    }
}

pub fn kinds(p: &Plan) -> Vec<u8> {
    p.nodes.iter().map(|n| n.node_type).collect()
}

pub fn parents(p: &Plan) -> Vec<u32> {
    p.nodes
        .iter()
        .map(|n| n.parent)
        .chain(p.regions.iter().map(|r| r.parent))
        .chain(p.component_uses.iter().map(|r| r.parent))
        .chain(p.component_slots.iter().map(|r| r.parent))
        .map(|v| v.map_or(u32::MAX, |id| id.0))
        .collect()
}

pub fn styles(p: &Plan) -> Vec<u32> {
    p.bindings
        .iter()
        .map(|b| ((b.kind as u32) << 16) | u32::from(b.id))
        .collect()
}

pub fn font_rows(p: &Plan) -> Query {
    let mut q = Query::default();
    q.a.extend([size(p.stacks.len()), size(p.families.len())]);
    for fam in &p.families {
        let start = size(q.text.len());
        let end = q.push(p.str(fam.name));
        q.a.extend([start, end]);
    }
    for stack in &p.stacks {
        q.a.push(stack.members.len);
        for id in stack.members.iter() {
            let m = p.stack_member(id);
            q.a.extend([m.kind as u32, m.family.map_or(u32::MAX, |x| x.0)]);
        }
    }
    for fam in &p.families {
        q.a.push(fam.faces.len);
        for id in fam.faces.iter() {
            let f = p.face(id);
            let start = size(q.text.len());
            let end = q.push(p.str(f.source));
            q.a.extend([
                start,
                end,
                f.weight.into(),
                f.weight_max.into(),
                u32::from(f.italic),
            ]);
        }
    }
    q
}

pub fn strings(p: &Plan) -> Query {
    let mut q = Query::default();
    q.a.push(0);
    for s in p.strings.iter() {
        let end = q.push(s);
        q.a.push(end);
    }
    q
}
pub fn raw_layers(p: &Plan) -> (Query, Vec<u32>) {
    let mut pool = strings(p);
    let base = size(pool.text.len());
    pool.text.extend_from_slice(&p.code);
    let mut rows = Vec::new();
    for b in p.bindings.iter() {
        let at = base + b.expr.offset;
        rows.extend([
            ((b.kind as u32) << 16) | u32::from(b.id),
            at,
            at + b.expr.len,
        ]);
    }
    (pool, rows)
}

pub fn node_tables(p: &Plan) -> (Vec<u8>, Vec<u32>, Vec<u8>) {
    let mut nodes = vec![];
    for n in p.nodes.iter() {
        let outer = n.arm.and_then(|a| p.region(p.arm(a).region).parent);
        nodes.extend([
            u32::from(n.node_type),
            n.parent.map_or(u32::MAX, |x| x.0),
            outer.map_or(u32::MAX, |x| x.0),
            n.bindings.start,
            n.bindings.len,
            n.handlers.start,
            n.handlers.len,
        ]);
    }
    let tabs = p.routes.iter().map(|r| r.tab as u8).collect();
    let events = p.handlers.iter().map(|h| h.event as u8).collect();
    (tabs, nodes, events)
}

pub fn body_rows(p: &Plan) -> Vec<u32> {
    let mut rows = vec![];
    p.each_code(&mut |code| rows.extend([code.offset, code.len]));
    rows
}

// Project the supplied serde_json::Value without reserializing or
// descending into ignored subtrees. Empty spans cannot name a grant.
pub fn value_rows(value: &serde_json::Value) -> Query {
    let mut q = Query::default();
    if let Some(obj) = value.as_object() {
        for (key, v) in obj {
            let start = size(q.text.len());
            let end = q.push(key);
            let items = v.as_array().map_or(&[][..], |a| &a[..]);
            q.a.extend([start, end, size(items.len())]);
            for x in items {
                let start = size(q.text.len());
                let end = q.push(x.as_str().unwrap_or(""));
                q.a.extend([start, end]);
            }
        }
    }
    q
}

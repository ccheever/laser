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

    pub fn diagnostic<'a>(rows: impl Iterator<Item = (u32, &'a str, &'a str)>) -> Self {
        let mut q = Self::default();
        for (node, property, reason) in rows {
            let mid = q.push(property);
            let end = q.push(reason);
            q.a.extend([node, mid, end]);
        }
        q
    }
}

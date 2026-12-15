use super::attrs::Stream;
use crate::Lowerer;
use contract_syntax::{Attr, Node, Span};

pub struct Tree {
    pub data: Vec<u8>,
    pub rows: Vec<u32>,
    pub keys: Vec<(Span, u32)>,
}
pub fn tree(nodes: &[Node], lower: Option<&Lowerer<'_>>) -> Tree {
    let mut res = Tree {
        data: vec![],
        rows: vec![],
        keys: vec![],
    };
    let mut pending = nodes
        .iter()
        .rev()
        .map(|n| (n, u32::MAX))
        .collect::<Vec<_>>();
    while let Some((node, parent)) = pending.pop() {
        let index = u32::try_from(res.keys.len()).unwrap();
        let (kind, name, attrs, span, instance) = match node {
            Node::Element {
                tag,
                attrs,
                span,
                instance,
                ..
            } => (0, tag.as_str(), attrs.as_slice(), *span, *instance),
            n => {
                let kind = match n {
                    Node::Each { .. } => 1,
                    Node::Use { .. } => 3,
                    Node::Children { .. } => 4,
                    _ => 2,
                };
                (kind, "", &[] as &[Attr], Span::default(), 0)
            }
        };
        let begin = res.data.len();
        res.data.extend_from_slice(name.as_bytes());
        let split = res.data.len();
        let mut scroll = false;
        if let (Some(l), Node::Element { .. }) = (lower, node) {
            let mut all = l
                .class_rows(attrs)
                .ok()
                .flatten()
                .map(|(_, r)| r)
                .unwrap_or_default();
            all.extend_from_slice(attrs);
            scroll = crate::overflow::Overflow::of(&all, "visible").may_scroll_y();
            res.data.extend(Stream::attrs(&all).data);
        }
        res.keys.push((span, instance));
        res.rows.extend([
            kind,
            parent,
            begin.try_into().unwrap(),
            split.try_into().unwrap(),
            split.try_into().unwrap(),
            res.data.len().try_into().unwrap(),
            u32::from(scroll),
            span.line,
            span.col,
            span.end_col,
            span.source_id,
            instance,
        ]);
        for list in node.child_lists().rev() {
            pending.extend(list.iter().rev().map(|n| (n, index)));
        }
    }
    res
}

// Project child lists in breadth-first order. K chooses its own traversal.
// The node and attribute indices are opaque handles for the original spans.
use crate::{Attr, Expr, Node, Span};

#[derive(Default)]
pub(crate) struct View<'a> {
    pub nodes: Vec<u32>,
    pub attrs: Vec<u32>,
    pub text: Vec<u8>,
    pub spans: Vec<Span>,
    pub original: Vec<&'a Attr>,
}

pub(crate) fn project(view: &[Node]) -> View<'_> {
    let mut q: Vec<_> = view.iter().collect();
    let mut v = View::default();
    let mut i = 0;
    while i < q.len() {
        let n = q[i];
        let first = q.len();
        for list in n.child_lists() {
            q.extend(list);
        }
        let start = v.original.len();
        let (tag, span) = match n {
            Node::Element { attrs, span, .. } => {
                for a in attrs {
                    v.attrs.push(u32::try_from(v.text.len()).unwrap());
                    // Only the fixed vocabulary PART is queried. A prefix
                    // longer than every token preserves all possible matches.
                    let end = a.name.floor_char_boundary(a.name.len().min(64));
                    v.text.extend(&a.name.as_bytes()[..end]);
                    v.attrs.push(u32::try_from(v.text.len()).unwrap());
                    v.attrs.push(match a.value {
                        Expr::Str(..) => u32::try_from(v.original.len()).unwrap(),
                        _ => u32::MAX,
                    });
                    v.original.push(a);
                }
                (0, *span)
            }
            Node::Use { .. } => (1, Span::default()),
            _ => (2, Span::default()),
        };
        v.nodes.extend([
            tag,
            u32::try_from(first).unwrap(),
            u32::try_from(q.len()).unwrap(),
            u32::try_from(start).unwrap(),
            u32::try_from(v.original.len()).unwrap(),
        ]);
        v.spans.push(span);
        i += 1;
    }
    v
}

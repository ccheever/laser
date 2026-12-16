use crate::{
    attribute_projection::{error, Stream},
    tags::Tag,
    LowerError,
};
use contract_syntax::{Attr, Node, Span};
use exact_kernel_style::{NodeType, PropId, StyleId};

pub(crate) fn tag(name: &str) -> Tag {
    let n = cl_ffi::cl_tables_tag(name.as_bytes()).unwrap();
    const NAMES: [&str; 11] = [
        "table", "caption", "thead", "tbody", "tfoot", "tr", "th", "td", "dl", "dt", "dd",
    ];
    const PROPS: [[(PropId, &str); 1]; 11] = {
        let mut a = [[(PropId::SemanticTag, "")]; 11];
        let mut i = 0;
        while i < 11 {
            a[i][0].1 = NAMES[i];
            i += 1;
        }
        a
    };
    Tag {
        node_type: NodeType::View,
        fixed_props: &PROPS[(n & 255) as usize],
        fixed_styles: match n >> 8 {
            1 => &[(StyleId::TextAlign, "center")],
            2 => &[(StyleId::FontWeight, "700"), (StyleId::TextAlign, "center")],
            _ => &[],
        },
        positional: None,
    }
}
pub(crate) fn is_div(tag: &str) -> bool {
    cl_ffi::cl_tables_is_div(tag.as_bytes()).unwrap()
}
pub(crate) fn check(
    tag: &str,
    parent: Option<&str>,
    group: bool,
    attrs: &[Attr],
    children: &[Node],
    span: Span,
) -> Result<(), LowerError> {
    let a = Stream::attrs(attrs);
    let ch = crate::attribute_projection::children_stream(children);
    let mut dst = vec![0; 512 + tag.len() + parent.unwrap_or_default().len() + ch.data.len()];
    let r = cl_ffi::cl_tables(
        tag.as_bytes(),
        parent.unwrap_or_default().as_bytes(),
        parent.is_some(),
        group,
        &a.data,
        &ch.data,
        &mut dst,
    )
    .unwrap();
    if r == 0 {
        return Ok(());
    }
    assert_ne!(r, u64::MAX, "invalid table projection");
    let pos = (r >> 32) as u32;
    let at = if pos == u32::MAX {
        span
    } else if (pos as usize) < a.data.len() {
        attrs[a.offsets.binary_search(&pos).unwrap()].span
    } else {
        children[ch
            .offsets
            .binary_search(&(pos - u32::try_from(a.data.len()).unwrap()))
            .unwrap()]
        .span()
    };
    Err(error(&dst[..r as u32 as usize], at))
}
pub(crate) fn implied_bodies(
    tag: &str,
    children: &[Node],
    span: Span,
    instance: u32,
) -> Option<Vec<Node>> {
    let (tree, lists) = crate::attribute_projection::tree(children);
    let mut runs = vec![0; tree.len() / 9];
    match cl_ffi::cl_tables_implied_bodies(tag.as_bytes(), &tree, &mut runs).unwrap() {
        0 => return None,
        1 => {}
        _ => panic!("invalid tree"),
    }
    // Materialize the edit list in reverse preorder, so child lists are
    // complete before their parents move them into the Rust return value.
    let mut result: Vec<Vec<Node>> = vec![vec![]; lists.len()];
    for (index, (nodes, indices, branches)) in lists.into_iter().enumerate().rev() {
        let mut it = nodes.iter().zip(indices).zip(branches).peekable();
        while let Some(((_, i), _)) = it.peek() {
            let run = runs[*i] as usize;
            let mut items = Vec::new();
            for ((node, _), subs) in it.by_ref().take(run.max(1)) {
                let mut n = node.clone();
                let mut take = |i: usize| std::mem::take(&mut result[subs[i]]);
                match &mut n {
                    Node::When {
                        then, otherwise, ..
                    } => {
                        *then = take(0);
                        *otherwise = take(1);
                    }
                    Node::Each { body, .. } => *body = take(0),
                    Node::Match { some, none, .. } => {
                        some.1 = take(0);
                        *none = take(1);
                    }
                    _ => {}
                }
                items.push(n);
            }
            if run > 0 {
                result[index].push(Node::Element {
                    tag: "tbody".into(),
                    positional: vec![],
                    attrs: vec![],
                    children: items,
                    span,
                    instance,
                });
            } else {
                result[index].append(&mut items)
            }
        }
    }
    Some(std::mem::take(&mut result[0]))
}

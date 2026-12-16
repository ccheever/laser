use crate::{
    LowerError,
    attribute_projection::{Stream, error},
    tags::Tag,
};
use contract_syntax::{Attr, Expr, Node, Span};
use exact_kernel_style::{NodeType, PropId, StyleId};

pub(crate) fn tag(name: &str) -> Tag {
    let n = cl_ffi::cl_tables_tag(tag_loan(name).as_bytes()).unwrap();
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
    cl_ffi::cl_tables_is_div(tag_loan(tag).as_bytes()).unwrap()
}
pub(crate) fn check(
    tag: &str,
    parent: Option<&str>,
    group: bool,
    attrs: &[Attr],
    children: &[Node],
    span: Span,
) -> Result<(), LowerError> {
    // A child decision may depend on both ends of a list. K keeps
    // witnesses as indices, so the public diagnostic can borrow any name.
    let mut witnesses = Vec::new();
    for page in children.chunks(8) {
        witnesses.extend(page);
        if witnesses.len() > 8 {
            let stream = child_page(&witnesses);
            let mut selected = [0; 4];
            let n = cl_ffi::cl_tables_page(&stream.data, &mut selected).unwrap();
            assert!((1..=4).contains(&n));
            witnesses = selected[..n as usize]
                .iter()
                .map(|&i| witnesses[i as usize])
                .collect();
        }
    }
    let ch = child_page(&witnesses);
    let mut pages = attrs.chunks(8).peekable();
    loop {
        let page = pages.next().unwrap_or_default();
        let mut a = Stream::new();
        for attr in page {
            let name = tag_loan(&attr.name);
            match &attr.value {
                Expr::Str(s, span) => a.push(name, &Expr::Str(tag_loan(s).into(), *span)),
                Expr::Call(_, _, s) | Expr::Template(_, s) => {
                    a.push(name, &Expr::Ident(String::new(), *s))
                }
                v => a.push(name, v),
            }
        }
        let last = pages.peek().is_none();
        let mut dst = [0; 1024];
        let r = cl_ffi::cl_tables(
            tag_loan(tag).as_bytes(),
            symbol(parent.unwrap_or_default(), PARENT).as_bytes(),
            parent.is_some(),
            group,
            &a.data,
            if last { &ch.data } else { &[] },
            &mut dst,
        )
        .unwrap();
        if r == 0 {
            if last {
                return Ok(());
            }
            continue;
        }
        assert_ne!(r, u64::MAX, "invalid table projection");
        let pos = (r >> 32) as u32;
        let mut child = "";
        let at = if pos == u32::MAX {
            span
        } else if (pos as usize) < a.data.len() {
            page[a.offsets.binary_search(&pos).unwrap()].span
        } else {
            let node = witnesses[ch
                .offsets
                .binary_search(&(pos - a.data.len() as u32))
                .unwrap()];
            if let Node::Element { tag, .. } = node {
                child = tag
            }
            node.span()
        };
        let mut err = error(&dst[..r as u32 as usize], at);
        if err.message.contains(MARK) {
            let mut parts = err.message.split(MARK);
            let mut text = parts.next().unwrap().to_owned();
            for part in parts {
                let (key, tail) = part.split_at(1);
                text.push_str(match key {
                    "t" => tag,
                    "p" => parent.unwrap(),
                    "c" => child,
                    _ => unreachable!(),
                });
                text.push_str(tail);
            }
            err.message = text;
        }
        return Err(err);
    }
}

// All literal names and scope words are shorter than 64 bytes. Longer
// strings have the unknown spelling class. Keep their source references
// for expansion only if K selects them in a diagnostic. The marker is
// longer than every unescaped loan and cannot occur in a fixed message.
const MARK: &str = ".................................................................";
const TAG: &str = ".................................................................t";
const PARENT: &str = ".................................................................p";
const CHILD: &str = ".................................................................c";
fn symbol<'a>(s: &'a str, token: &'static str) -> &'a str {
    if s.len() > 64 { token } else { s }
}
pub(crate) fn tag_loan(s: &str) -> &str {
    symbol(s, TAG)
}
fn child_page(nodes: &[&Node]) -> Stream {
    let mut out = Stream::new();
    for n in nodes {
        match n {
            Node::Element { tag, span, .. } => {
                out.push(symbol(tag, CHILD), &Expr::Str(String::new(), *span))
            }
            _ => out.push("", &Expr::Ident(String::new(), n.span())),
        }
    }
    out
}
pub(crate) fn implied_bodies(
    tag: &str,
    children: &[Node],
    span: Span,
    instance: u32,
) -> Option<Vec<Node>> {
    let (tree, lists, kinds) = crate::attribute_projection::page_tree(children, 8);
    let runs = if tree.len() / 9 == kinds.len() {
        let mut counts = vec![0; kinds.len()];
        match cl_ffi::cl_tables_implied_bodies(tag_loan(tag).as_bytes(), &tree, &mut counts)
            .unwrap()
        {
            0 => return None,
            1 => {}
            _ => panic!("invalid tree"),
        }
        counts.into_iter().map(u64::from).collect::<Vec<_>>()
    } else {
        if cl_ffi::cl_tables_tag(tag_loan(tag).as_bytes()).unwrap() != 0 {
            return None;
        }
        let mut masks = vec![2; lists.len()];
        let mut runs = vec![0; kinds.len()];
        for (id, (_, indices, branches)) in lists.iter().enumerate().rev() {
            let mut state = [2, 0];
            for (&index, subs) in indices.iter().zip(branches).rev() {
                let mut child = [2, 0];
                for &sub in subs {
                    let r = cl_ffi::cl_tables_branch(4, masks[sub], &mut child).unwrap();
                    assert_eq!(r, child[0]);
                }
                let run =
                    cl_ffi::cl_tables_branch(kinds[index].into(), child[0] as u32, &mut state)
                        .unwrap();
                assert_ne!(run, u64::MAX);
                runs[index] = run;
            }
            masks[id] = state[0] as u32;
        }
        if masks[0] & 1 == 0 {
            return None;
        }
        runs
    };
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
                if run > 0 {
                    items.push(n);
                    continue;
                }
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

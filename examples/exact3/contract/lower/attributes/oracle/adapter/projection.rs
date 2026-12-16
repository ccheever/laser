use crate::LowerError;
use contract_syntax::{Attr, Expr, Span};
use exact_kernel_style::StyleId;
pub use stream::Stream;

pub fn fixed(rows: &[(StyleId, &str)]) -> Vec<u8> {
    let mut stream = Stream::new();
    for &(id, value) in rows {
        stream.push(id.name(), &Expr::Str(value.into(), Span::default()));
    }
    stream.data
}
pub fn error(data: &[u8], span: Span) -> LowerError {
    let text = std::str::from_utf8(data).unwrap();
    let (id, message) = text.split_once('\0').unwrap();
    let id = match id {
        "lower-scroll-unbounded" => "lower-scroll-unbounded",
        "lower-attr-value" => "lower-attr-value",
        "lower-attr-type" => "lower-attr-type",
        "lower-attr-tag" => "lower-attr-tag",
        "lower-layout-pan-cancel" => "lower-layout-pan-cancel",
        "lower-match-subject" => "lower-match-subject",
        "lower-handler-tag" => "lower-handler-tag",
        "lower-handler-arity" => "lower-handler-arity",
        "lower-handler" => "lower-handler",
        "lower-handler-type" => "lower-handler-type",
        "lower-unknown-action" => "lower-unknown-action",
        "lower-dl-content" => "lower-dl-content",
        "lower-table-content" => "lower-table-content",
        "lower-route-field" => "lower-route-field",
        _ => panic!("unmapped diagnostic {id}"),
    };
    LowerError {
        id,
        message: message.into(),
        span,
    }
}
pub fn checked(value: u32) -> bool {
    assert!(value <= 1);
    value != 0
}
use contract_syntax::Node;
pub fn children_stream(children: &[Node]) -> Stream {
    let mut stream = Stream::new();
    for child in children {
        match child {
            Node::Element { tag, span, .. } => stream.push(tag, &Expr::Str(String::new(), *span)),
            _ => stream.push("", &Expr::Ident(String::new(), child.span())),
        }
    }
    stream
}
type List<'a> = (&'a [Node], Vec<usize>, Vec<Vec<usize>>);
pub fn tree(nodes: &[Node]) -> (Vec<u8>, Vec<List<'_>>) {
    let (data, lists, _) = page_tree(nodes, usize::MAX);
    (data, lists)
}
pub fn page_tree(nodes: &[Node], limit: usize) -> (Vec<u8>, Vec<List<'_>>, Vec<u8>) {
    let mut kinds = Vec::new();
    let mut data = Vec::new();
    let mut lists: Vec<List> = vec![(nodes, vec![], vec![])];
    let mut stack = vec![(0, 0, None::<usize>)];
    while let Some((id, i, close)) = stack.pop() {
        if let Some(at) = close {
            let end = u32::try_from(data.len() / 9).unwrap();
            data[at + 5..at + 9].copy_from_slice(&end.to_le_bytes());
            continue;
        }
        let siblings = lists[id].0;
        let Some(n) = siblings.get(i) else { continue };
        let at = data.len();
        let k = match n {
            Node::Element { tag, .. } => u8::from(tag == "tr"),
            Node::Use { .. } | Node::Children { .. } => 0,
            Node::Match { .. } | Node::When { .. } | Node::Each { .. } => 2,
            _ => 3,
        };
        stack.push((id, i + 1, None));
        lists[id].1.push(kinds.len());
        kinds.push(k);
        if kinds.len() <= limit && id <= u32::MAX as usize {
            data.push(k);
            data.extend((id as u32).to_le_bytes());
            data.extend(0u32.to_le_bytes());
            stack.push((id, i, Some(at)));
        }

        let mut subs = Vec::new();
        if k >= 2 {
            for sub in n.child_lists() {
                subs.push(lists.len());
                lists.push((sub, vec![], vec![]));
            }
            for &s in subs.iter().rev() {
                stack.push((s, 0, None))
            }
        }

        lists[id].2.push(subs);
    }
    (data, lists, kinds)
}
pub fn policy_stream(fields: &[Attr]) -> Stream {
    let mut result = Stream::new();
    for a in fields {
        result.push(
            &a.name,
            &match &a.value {
                Expr::Ident(id, s) => Expr::Str(id.clone(), *s),
                _ => Expr::Ident(String::new(), a.span),
            },
        );
    }
    result
}
pub fn leaves(value: &Expr) -> Vec<u8> {
    let mut s = Stream::new();
    let mut stack = vec![value];
    while let Some(v) = stack.pop() {
        match v {
            Expr::Ternary(_, a, b, _) => {
                stack.push(b);
                stack.push(a)
            }
            _ => s.push("", v),
        }
    }
    s.data
}

pub fn tab_input(children: &[Node]) -> (Vec<u32>, Stream, Vec<&Expr>) {
    enum Event<'a> {
        List(&'a [Node]),
        Item(&'a Node),
    }
    let mut tree = Vec::new();
    let mut fields = Stream::new();
    let mut values = Vec::new();
    let mut stack = vec![Event::List(children)];
    while let Some(event) = stack.pop() {
        let start = fields.data.len();
        let (kind, width) = match event {
            Event::List(list) => {
                stack.extend(list.iter().rev().map(Event::Item));
                (13, list.len())
            }
            Event::Item(n) => {
                let tag = match n {
                    Node::Element { attrs, .. } => {
                        for a in attrs {
                            fields.push(&a.name, &a.value);
                            values.push(&a.value);
                        }
                        0
                    }
                    Node::Use { .. } => 1,
                    Node::Children { .. } => 2,
                    Node::When { .. } => 3,
                    Node::Each { .. } => 4,
                    Node::Match { .. } => 5,
                    Node::MatchArms { .. } => 6,
                    Node::Empty(_) => 7,
                    Node::Hole(_) => 8,
                    Node::Let { .. } => 9,
                    Node::WithStyle { .. } => 10,
                    Node::Section { .. } => 11,
                    Node::Slot { .. } => 12,
                };
                let lists = match n {
                    Node::When { .. } | Node::Match { .. } => 2,
                    Node::MatchArms { arms, .. } => arms.len(),
                    Node::Children { .. } | Node::Empty(_) | Node::Hole(_) | Node::Slot { .. } => 0,
                    _ => 1,
                };
                let mark = stack.len();
                stack.extend(
                    n.scoped_child_lists()
                        .take(lists)
                        .map(|(list, _)| Event::List(list)),
                );
                stack[mark..].reverse();
                (tag, lists)
            }
        };
        tree.extend([
            kind,
            u32::try_from(width).unwrap(),
            u32::try_from(fields.data.len() - start).unwrap(),
        ]);
    }
    (tree, fields, values)
}

// Serialize syntax edges without deciding which names shadow the query.
pub fn read_input(nodes: &[Node]) -> Stream {
    enum Event<'a> {
        Node(&'a Node),
        Expr(&'a Expr),
        Binder(&'a str),
        Close,
    }
    let mut stack: Vec<_> = nodes.iter().rev().map(Event::Node).collect();
    let mut stream = Stream::new();
    let span = Span::default();
    while let Some(event) = stack.pop() {
        let base = stack.len();
        match event {
            Event::Node(n) => {
                stack.extend(n.exprs().map(Event::Expr));
                for (sub, binds) in n.scoped_child_lists() {
                    stack.extend(binds.iter().map(Event::Binder));
                    stack.extend(sub.iter().map(Event::Node));
                    stack.extend(binds.iter().map(|_| Event::Close));
                }
            }
            Event::Expr(e) => {
                if let Expr::Ident(id, _) = e {
                    stream.push(id, &Expr::Str(String::new(), span));
                }
                for (sub, binds) in e.scoped_operands() {
                    stack.extend(binds.iter().map(Event::Binder));
                    stack.push(Event::Expr(sub));
                    stack.extend(binds.iter().map(|_| Event::Close));
                }
            }
            Event::Binder(name) => stream.push(name, &Expr::Bool(false, span)),
            Event::Close => stream.push("", &Expr::Ident(String::new(), span)),
        }
        stack[base..].reverse();
    }
    stream
}

pub fn geometry_input(a: &Attr) -> Stream {
    use contract_syntax::TemplatePart;
    let mut stream = Stream::new();
    let opaque = Expr::Ident(String::new(), a.span);
    match &a.value {
        Expr::Str(..) => stream.push("", &a.value),
        Expr::Template(parts, _) => {
            for part in parts {
                match part {
                    TemplatePart::Text(s) => stream.push("", &Expr::Str(s.clone(), a.span)),
                    TemplatePart::Expr(e @ Expr::Number(..)) => stream.push("", e),
                    TemplatePart::Expr(_) => stream.push("", &opaque),
                }
            }
        }
        _ => {}
    }
    stream
}

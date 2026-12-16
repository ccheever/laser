use crate::cx::LowerCx;
use contract_syntax::{Attr, Expr, Node, Span, StyleDecl};
use std::collections::HashMap;

fn id(i: usize) -> u32 {
    i.try_into().unwrap()
}

#[derive(Default)]
pub(super) struct View<'a> {
    pub text: String,
    pub spans: Vec<Span>,
    span_ids: HashMap<Span, u32>,
    pub refs: Vec<&'a Attr>,
    pub attrs: Vec<u32>,
    pub expr: Vec<u32>,
    pub classes: Vec<u32>,
    pub nodes: Vec<u32>,
    pub targets: Vec<u32>,
    pub roles: Vec<u32>,
}
impl<'a> View<'a> {
    fn span(&mut self, s: Span) -> u32 {
        *self.span_ids.entry(s).or_insert_with(|| {
            let i = id(self.spans.len());
            self.spans.push(s);
            i
        })
    }
    fn word(&mut self, s: &str) -> [u32; 2] {
        let start = id(self.text.len());
        self.text += s;
        [start, id(self.text.len())]
    }
    fn leaf(&mut self, e: &Expr) {
        let mut stack = vec![e];
        while let Some(v) = stack.pop() {
            let (kind, s) = match v {
                Expr::None(_) => (0, ""),
                Expr::Str(s, _) => (1, s.as_str()),
                Expr::Ident(s, _) => (2, s.as_str()),
                Expr::Bool(false, _) => (3, ""),
                Expr::Ternary(_, a, b, _) => {
                    stack.push(b);
                    stack.push(a);
                    (5, "")
                }
                _ => (4, ""),
            };
            let [a, b] = self.word(s);
            self.expr.extend([kind, a, b]);
        }
    }
    pub fn attributes(&mut self, attrs: &'a [Attr]) -> [u32; 2] {
        let lo = id(self.refs.len());
        for attr in attrs {
            self.refs.push(attr);
            let [a, b] = self.word(&attr.name);
            let first = id(self.expr.len() / 3);
            self.leaf(&attr.value);
            let span = self.span(attr.span);
            self.attrs
                .extend([a, b, first, id(self.expr.len() / 3), span]);
        }
        [lo, id(self.refs.len())]
    }
    pub fn new(styles: &'a [StyleDecl]) -> Self {
        let mut v = Self::default();
        v.styles(styles);
        v
    }
    pub fn styles(&mut self, styles: &'a [StyleDecl]) {
        for s in styles {
            let name = self.word(&s.name);
            let rows = self.attributes(&s.attrs);
            self.classes.extend(name);
            self.classes.extend(rows);
        }
    }
    pub fn pack(&mut self, cx: &LowerCx, view: &'a [Node]) {
        for t in crate::icons::shipped(cx) {
            for word in [
                &t.name,
                &t.described(),
                &crate::icons::without(&t.name).unwrap_or_default(),
            ] {
                let range = self.word(word);
                self.targets.extend(range);
            }
        }
        for (role, at) in crate::theme::overridden_roles(cx) {
            let [a, b] = self.word(&role);
            let s = self.span(at);
            self.roles.extend([a, b, s]);
        }
        let mut todo: Vec<_> = view.iter().rev().map(|n| (n, u32::MAX)).collect();
        while let Some((node, mut parent)) = todo.pop() {
            if let Node::Element {
                tag,
                attrs,
                span,
                positional,
                ..
            } = node
            {
                let [a, b] = self.word(tag);
                let [lo, hi] = self.attributes(attrs);
                let first = id(self.expr.len() / 3);
                for e in positional {
                    let (kind, word) = match e {
                        Expr::Ident(s, _) => (2, s.as_str()),
                        Expr::Str(s, _) => (1, s.as_str()),
                        _ => (4, ""),
                    };
                    let [start, end] = self.word(word);
                    self.expr.extend([kind, start, end]);
                }
                let i = id(self.nodes.len() / 8);
                self.nodes.extend([
                    a,
                    b,
                    lo,
                    hi,
                    span.line,
                    first,
                    parent,
                    id(self.expr.len() / 3),
                ]);
                parent = i;
            }
            let children = node.child_lists().flatten().collect::<Vec<_>>();
            todo.extend(children.into_iter().rev().map(|n| (n, parent)));
        }
    }
}

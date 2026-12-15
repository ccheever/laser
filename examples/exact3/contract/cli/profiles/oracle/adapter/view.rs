// A temporary projection of syntax rows. No profile rules live in this view.
// Store the end of each subtree so K can choose preorder or sibling steps.
use crate::{CompileError, Manifest};
use contract_syntax::{Attr, Expr, File, Node, Span, Stmt, TemplatePart};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct View {
    pub data: Vec<u8>,
    pub spans: Vec<Span>,
    index: HashMap<Span, u32>,
}
pub(crate) fn size(n: usize) -> u32 {
    n.try_into().expect("profile loan exceeds u32")
}
impl View {
    fn begin(&mut self, tag: u8, span: Span, bytes: &[u8]) -> usize {
        let pos = self.data.len();
        let id = *self.index.entry(span).or_insert_with(|| {
            self.spans.push(span);
            size(self.spans.len() - 1)
        });
        self.data.extend([0; 4]);
        self.data.extend(id.to_le_bytes());
        self.data.push(tag);
        self.data.extend(size(bytes.len()).to_le_bytes());
        self.data.extend(bytes);
        pos
    }
    fn end(&mut self, pos: usize) {
        let n = size(self.data.len());
        self.data[pos..pos + 4].copy_from_slice(&n.to_le_bytes());
    }
    fn leaf(&mut self, tag: u8, span: Span, text: &str) {
        let pos = self.begin(tag, span, text.as_bytes());
        self.end(pos);
    }
    fn expr(&mut self, e: &Expr) {
        let span = e.span();
        match e {
            Expr::Str(s, _) => self.leaf(9, span, s),
            Expr::Ident(s, _) => self.leaf(10, span, s),
            Expr::Number(x, _) => {
                let pos = self.begin(11, span, &x.to_le_bytes());
                self.end(pos)
            }
            Expr::Ternary(_, a, b, _)
            | Expr::Match {
                some: a, none: b, ..
            } => {
                let pos = self.begin(
                    if matches!(e, Expr::Ternary(..)) {
                        12
                    } else {
                        13
                    },
                    span,
                    b"",
                );
                self.expr(a);
                self.expr(b);
                self.end(pos);
            }
            Expr::Let { body, .. } => {
                let pos = self.begin(13, span, b"");
                self.expr(body);
                self.end(pos);
            }
            Expr::Template(parts, _) => {
                let pos = self.begin(14, span, b"");
                for p in parts {
                    match p {
                        TemplatePart::Text(s) => self.leaf(15, span, s),
                        TemplatePart::Expr(e) => self.expr(e),
                    }
                }
                self.end(pos)
            }
            _ => self.leaf(16, span, ""),
        }
    }
    fn attrs(&mut self, attrs: &[Attr], profile: u8) {
        for a in attrs {
            let pos = self.begin(2, a.span, a.name.as_bytes());
            self.expr(&a.value);
            if profile >= 3 {
                self.lower(a, profile);
            }
            self.end(pos);
        }
    }
    fn nodes(&mut self, nodes: &[Node], profile: u8) {
        for n in nodes {
            if let Node::Element {
                tag,
                attrs,
                span,
                positional,
                children,
                ..
            } = n
            {
                let pos = self.begin(1, *span, tag.as_bytes());
                self.attrs(attrs, profile);
                for value in positional {
                    let arg = self.begin(3, value.span(), b"");
                    self.expr(value);
                    self.end(arg);
                }
                self.nodes(children, profile);
                self.end(pos);
            } else {
                for list in n.child_lists() {
                    self.nodes(list, profile);
                }
            }
        }
    }
    fn statements(&mut self, body: &[Stmt]) {
        let block = self.begin(17, Span::default(), b"");
        for s in body {
            let (kind, span, name) = match s {
                Stmt::Command { name, span, .. } => (5, *span, name.as_str()),
                Stmt::If { .. } => (18, Span::default(), ""),
                Stmt::Match { .. } => (19, Span::default(), ""),
                Stmt::MatchArms { .. } => (25, Span::default(), ""),
                Stmt::Call { .. } => (26, Span::default(), ""),
                _ => (16, Span::default(), ""),
            };
            let pos = self.begin(kind, span, name.as_bytes());
            match s {
                Stmt::Command { args, .. } => {
                    for e in args {
                        self.expr(e);
                    }
                }
                Stmt::If {
                    then, otherwise, ..
                }
                | Stmt::Match {
                    some: (_, then),
                    none: otherwise,
                    ..
                } => {
                    self.statements(then);
                    self.statements(otherwise);
                }
                Stmt::MatchArms { arms, .. } => {
                    for a in arms {
                        self.statements(&a.body);
                    }
                }
                Stmt::Call { body, .. } => self.statements(body),
                _ => {}
            }
            self.end(pos);
        }
        self.end(block);
    }
    pub fn file(file: &File, profile: u8) -> Self {
        let mut v = Self::default();
        v.spans.push(Span::default());
        v.index.insert(Span::default(), 0);
        if profile >= 3 {
            if let Err(err) = contract_lower::check_collection_port(file) {
                let e = CompileError::from(err);
                let pos = v.begin(38, e.span, e.id.as_bytes());
                v.leaf(39, e.span, &e.message);
                v.end(pos);
                return v;
            }
        }
        if let Some(r) = &file.routes {
            let pos = v.begin(7, r.span, b"");
            for row in &r.rows {
                let i = v.begin(6, r.span, row.pattern.as_bytes());
                if row.tab {
                    v.leaf(27, r.span, "");
                }
                if row.notfound {
                    v.leaf(28, r.span, "");
                }
                v.end(i);
            }
            v.end(pos);
        }
        for style in &file.styles {
            let pos = v.begin(4, Span::default(), style.name.as_bytes());
            v.attrs(&style.attrs, profile);
            v.end(pos);
        }
        for c in &file.components {
            let pos = v.begin(8, Span::default(), c.name.as_bytes());
            v.nodes(&c.view, profile);
            if profile == 2 {
                for a in &c.actions {
                    v.statements(&a.body);
                }
            }
            v.end(pos);
        }
        v
    }
    fn json(&mut self, v: &Value) {
        let span = Span::default();
        match v {
            Value::String(s) => self.leaf(22, span, s),
            Value::Object(map) => {
                let pos = self.begin(20, span, b"");
                for (k, value) in map {
                    let key = self.begin(24, span, k.as_bytes());
                    self.json(value);
                    self.end(key);
                }
                self.end(pos)
            }
            Value::Array(list) => {
                let pos = self.begin(21, span, b"");
                for v in list {
                    self.json(v);
                }
                self.end(pos)
            }
            _ => self.leaf(23, span, ""),
        }
    }
    pub fn manifest(m: &Manifest) -> Vec<u8> {
        let mut view = Self::default();
        view.json(&m.json);
        view.data
    }
    fn lower(&mut self, a: &Attr, profile: u8) {
        use contract_lower::tags::{attr_valued, AttrTarget::*};
        let mut plain = a.clone();
        if profile == 4 {
            let offset = plain_index(&plain.name);
            plain.name.drain(..offset);
        }
        let a = &plain;
        let span = a.span;
        match attr_valued(&a.name, &a.value) {
            Some(Handler(name)) => self.leaf(30, span, name),
            Some(DataTransfer) => self.leaf(31, span, ""),
            Some(Surface | MediaMetadata) => self.leaf(32, span, ""),
            Some(Prop(p) | InvertedBoolProp(p)) => {
                let pos = self.begin(33, span, p.name().as_bytes());
                let id = self.begin(29, span, &(p as u32).to_le_bytes());
                self.end(id);
                self.end(pos)
            }
            Some(target @ (Styles(_) | Shorthand | Flex)) => {
                let pos = self.begin(35, span, b"");
                if let Styles(rows) = target {
                    for row in rows {
                        let id = self.begin(34, span, row.name().as_bytes());
                        let bit = self.begin(29, span, &row.bit().to_le_bytes());
                        self.end(bit);
                        self.end(id)
                    }
                }
                if profile == 4 {
                    if let Ok(rows) = contract_lower::style_values(&a.name, &a.value) {
                        for (row, e) in rows {
                            let id = self.begin(36, span, row.name().as_bytes());
                            let bit = self.begin(29, span, &row.bit().to_le_bytes());
                            self.end(bit);
                            self.expr(&e);
                            self.end(id)
                        }
                    }
                    let mut errors = vec![];
                    crate::snapshot::values::attribute(a, &mut errors, true);
                    for error in errors {
                        let id = self.begin(37, error.span, error.id.as_bytes());
                        self.leaf(39, error.span, &error.message);
                        self.end(id)
                    }
                }
                self.end(pos)
            }
            None => {}
        }
    }
}

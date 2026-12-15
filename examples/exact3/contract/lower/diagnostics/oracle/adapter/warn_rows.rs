use crate::{LowerError, diagnostics_rows::*};
use contract_syntax::{Attr, Component, Expr, File, Node, Span, Stmt, StyleDecl};
impl<'a> Tree<'a> {
    pub fn warning_attrs(&mut self, attrs: &'a [Attr]) {
        for a in attrs {
            let handler = contract_types::is_handler(&a.name, &a.value);
            let i = self.open(
                20,
                &a.name,
                a.span,
                handler.into(),
                super::contrast::dark_accent_fill(&a.value).into(),
            );
            self.attrs[i] = Some(a);
            self.expr(&a.value);
            self.close();
        }
    }
    pub fn view(&mut self, nodes: &'a [Node]) {
        for node in nodes {
            let i = self.node(node);
            match node {
                Node::Element {
                    tag,
                    attrs,
                    positional,
                    ..
                } => {
                    self.rows[i][10] = word(positional.len());
                    self.rows[i][11] =
                        u32::from(crate::tags::tag(tag).is_some_and(|t| t.node_type.is_metadata()));
                    self.warning_attrs(attrs);
                }
                Node::Let { value, .. }
                | Node::Match { subject: value, .. }
                | Node::Each { list: value, .. } => {
                    self.expr(value);
                }
                _ => {}
            }
            for (j, (list, names)) in node.scoped_child_lists().enumerate() {
                self.open(14, "", node.span(), word(j), 0);
                for name in names.iter() {
                    self.leaf(15, name, node.span(), 0, 0);
                }
                self.view(list);
                self.close();
            }
            self.close();
        }
    }
    fn block(&mut self, stmts: &'a [Stmt], binds: &[String]) {
        self.open(88, "", Span::default(), 0, 0);
        for b in binds {
            self.leaf(89, b, Span::default(), 0, 0);
        }
        for s in stmts {
            match s {
                Stmt::Let { name, expr, span } => {
                    self.open(84, name, *span, 0, 0);
                    self.expr(expr);
                }
                Stmt::Assign { target, expr, span } => {
                    self.open(85, target, *span, 0, 0);
                    self.expr(expr);
                }
                Stmt::Send {
                    source, args, span, ..
                } => {
                    self.open(86, source, *span, 0, 0);
                    for e in args {
                        self.expr(e);
                    }
                }
                Stmt::If {
                    then,
                    otherwise,
                    span,
                    ..
                } => {
                    self.open(91, "", *span, 0, 0);
                    self.block(then, &[]);
                    self.block(otherwise, &[]);
                }
                Stmt::Match {
                    subject,
                    some,
                    none,
                    span,
                } => {
                    self.open(92, "", *span, 0, 0);
                    self.expr(subject);
                    self.block(&some.1, std::slice::from_ref(&some.0));
                    self.block(none, &[]);
                }
                Stmt::MatchArms {
                    subject,
                    arms,
                    span,
                    ..
                } => {
                    self.open(93, "", *span, 0, 0);
                    self.expr(subject);
                    for arm in arms {
                        self.block(&arm.body, arm.pattern.bindings());
                    }
                }
                Stmt::Call {
                    action, body, span, ..
                } => {
                    self.open(87, action, *span, 0, 0);
                    self.block(body, &[]);
                }
                _ => continue,
            }
            self.close();
        }
        self.close();
    }
    pub fn defs(&mut self, root: &'a Component, fns: &'a [contract_syntax::FnDecl]) {
        for b in &root.derives {
            self.open(63, &b.name, b.span, 0, 0);
            self.expr(&b.expr);
            self.close();
        }
        for f in fns {
            self.open(81, &f.name, f.span, 0, 0);
            for p in &f.params {
                self.leaf(82, &p.name, f.span, 0, 0);
            }
            self.expr(&f.body);
            self.close();
        }
    }
    pub fn diagnostics(&mut self, errors: &[LowerError]) {
        for e in errors {
            self.open(71, e.id, e.span, 0, 0);
            self.leaf(72, &e.message, e.span, 0, 0);
            self.close();
        }
    }
    pub fn clock(root: &'a Component, file: &'a File, prior: &[LowerError]) -> Self {
        let mut t = Self::new();
        t.rows[0][10] = word(root.persist.len());
        t.rows[0][11] = word(root.mutations.len());
        t.diagnostics(prior);
        for s in &root.states {
            t.open(80, &s.name, s.span, root.persists(&s.name).into(), 0);
            t.expr(&s.expr);
            t.close();
        }
        t.defs(root, &file.fns);
        for a in &root.actions {
            t.open(83, &a.name, a.span, 0, 0);
            for p in &a.params {
                t.leaf(82, &p.name, a.span, 0, 0);
            }
            t.block(&a.body, &[]);
            t.close();
        }
        for tool in &root.tools {
            t.leaf(90, &tool.action.0, Span::default(), 0, 0);
        }
        for m in &file.modules {
            if let Some(action) = &m.handler {
                t.leaf(90, action, Span::default(), 0, 0);
            }
        }
        t.view(&root.view);
        t
    }
    pub fn emit(&mut self, op: u32, out: &mut Vec<LowerError>) {
        let response = call(op, &self.pack());
        let mut bytes = response.as_slice();
        while !bytes.is_empty() {
            let (r, rest) = bytes.split_at(read(bytes));
            let id = match read(&r[4..]) {
                1 => "type-performance-now-persisted",
                2 => "lower-back-twice",
                3 => "lower-colour-one-scheme",
                x => panic!("{x}"),
            };
            let span = self.spans[read(&r[24..])];
            assert_eq!(
                span,
                Span::at(
                    crate::diagnostics_rows::word(read(&r[8..])),
                    crate::diagnostics_rows::word(read(&r[12..])),
                    crate::diagnostics_rows::word(read(&r[16..])),
                    crate::diagnostics_rows::word(read(&r[20..]))
                )
            );
            out.push(LowerError {
                id,
                span,
                message: String::from_utf8(r[28..].to_vec()).unwrap(),
            });
            bytes = rest;
        }
    }
}

pub(super) fn clock(root: &Component, file: &File, out: &mut Vec<LowerError>) {
    Tree::clock(root, file, out).emit(16, out)
}

pub(super) fn scheme(
    root: &Component,
    styles: &[StyleDecl],
    fns: &[contract_syntax::FnDecl],
    theme: Option<&contract_syntax::ThemeDecl>,
    tokens: &[(String, String, bool)],
    design: bool,
    out: &mut Vec<LowerError>,
) {
    use exact_kernel_style::style::roles::{role, role_of};
    let mut t = Tree::new();
    t.rows[0][10] = design.into();
    t.defs(root, fns);
    for r in &root.resources {
        t.leaf(94, &r.source, r.span, 0, 0);
    }
    for e in theme.into_iter().flat_map(|t| &t.entries) {
        t.open(
            95,
            &e.name,
            e.span,
            0,
            matches!(e.value, Expr::Str(..)).into(),
        );
        for name in [&e.name, &format!("-exact-{}", e.name)] {
            t.leaf(96, name, e.span, role(name).is_some().into(), 0);
            if let Some(r) = role(name).and_then(role_of) {
                t.leaf(97, r.name, e.span, 0, 0);
            }
        }
        t.close();
    }
    for (name, value, all) in tokens {
        t.open(98, name, Span::default(), (*all).into(), 0);
        t.leaf(99, value, Span::default(), 0, 0);
        t.close();
    }
    for s in styles {
        t.open(21, &s.name, s.span, 0, 0);
        t.warning_attrs(&s.attrs);
        t.close();
    }
    t.view(&root.view);
    t.emit(25, out)
}

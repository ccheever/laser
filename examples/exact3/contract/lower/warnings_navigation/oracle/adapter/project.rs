use contract_syntax::{Expr, Node, Span, TemplatePart};
#[derive(Default)]
pub(super) struct Tree {
    pub(super) w: Vec<u32>,
    pub(super) t: Vec<u8>,
    pub(super) spans: Vec<Span>,
    parent: u32,
}
impl Tree {
    pub(super) fn new() -> Self {
        Self {
            w: vec![0; 12],
            spans: vec![Span::default()],
            ..Self::default()
        }
    }
    fn begin(&mut self, k: u32, s: &str, span: Span) {
        let i = u32::try_from(self.w.len()).unwrap();
        let start = u32::try_from(self.t.len()).unwrap();
        let len = u32::try_from(s.len()).expect("text length exceeds u32");
        start.checked_add(len).expect("text pool exceeds u32");
        i.checked_add(12).expect("word loan exceeds u32");
        self.t.extend(s.as_bytes());
        self.w.extend([
            k,
            0,
            self.parent,
            start,
            len,
            0,
            0,
            span.source_id,
            span.line,
            span.col,
            span.end_col,
            i / 12,
        ]);
        self.spans.push(span);
        self.parent = i;
    }
    fn end(&mut self) {
        let i = self.parent as usize;
        self.w[i + 1] = u32::try_from(self.w.len()).unwrap();
        self.parent = self.w[i + 2];
    }
    fn leaf(&mut self, k: u32, s: &str) {
        self.begin(k, s, Span::default());
        self.end();
    }
    pub(super) fn expr(&mut self, e: &Expr) {
        let detail;
        let (k, s): (_, &str) = match e {
            Expr::Str(s, _) => (30, s),
            Expr::Ident(s, _) => (31, s),
            Expr::Number(..) => (32, ""),
            Expr::Bool(b, _) => (33, if *b { "true" } else { "false" }),
            Expr::None(_) => (34, ""),
            Expr::Member(_, s, _) => (35, s),
            Expr::Call(s, ..) => (36, s),
            Expr::List(..) => (37, ""),
            Expr::Some(..) => (38, ""),
            Expr::Unary(op, ..) => {
                detail = format!("{op:?}");
                (39, &detail)
            }
            Expr::Binary(op, ..) => {
                detail = format!("{op:?}");
                (40, &detail)
            }
            Expr::Ternary(..) => (41, ""),
            Expr::Template(..) => (42, ""),
            Expr::NamedArg(s, ..) => (43, s),
            Expr::Typed(_, ty, _) => {
                use contract_syntax::VisitSpans;
                let mut ty = ty.clone();
                ty.visit_spans(&mut |s| *s = Span::default());
                detail = format!("{ty:?}");
                (44, &detail)
            }
            Expr::Let { name, .. } => (45, name),
            Expr::RecordUpdate { .. } => (46, "record"),
            Expr::Hole(_) => (46, "hole"),
            other => {
                detail = match other {
                    Expr::Match { var, .. } => format!("match:{var:?}"),
                    Expr::ParseId {
                        entity, carrier, ..
                    } => format!("parse:{entity:?}:{carrier:?}"),
                    Expr::EnumVariant {
                        enum_name, variant, ..
                    } => format!("variant:{enum_name:?}:{variant:?}"),
                    Expr::EnumMatch { outcome, arms, .. } => format!(
                        "enum:{:?}:{:?}",
                        outcome
                            .as_ref()
                            .map(|o| (&o.name, o.is_mutation, o.gate.is_some())),
                        arms.iter().map(|a| &a.pattern).collect::<Vec<_>>()
                    ),
                    Expr::OutcomeIs { variant, .. } => format!("is:{variant:?}"),
                    Expr::Arrow { params, .. } => format!("arrow:{params:?}"),
                    _ => unreachable!(),
                };
                (46, &detail)
            }
        };
        self.begin(k, s, e.span());
        if let Expr::Number(n, _) = e {
            self.w[self.parent as usize + 5] = n.to_bits() as u32;
            self.w[self.parent as usize + 6] = (n.to_bits() >> 32) as u32;
        }
        if let Expr::Template(parts, _) = e {
            for p in parts {
                match p {
                    TemplatePart::Text(s) => self.leaf(47, s),
                    TemplatePart::Expr(x) => self.expr(x),
                }
            }
        } else {
            for (x, binds) in e.scoped_operands() {
                for b in binds.iter() {
                    self.leaf(48, b);
                }
                self.expr(x);
            }
        }
        self.end();
    }
    fn attrs(&mut self, attrs: &[contract_syntax::Attr]) {
        for a in attrs {
            self.begin(20, &a.name, a.span);
            self.expr(&a.value);
            self.end();
        }
    }
    pub(super) fn nodes(&mut self, ns: &[Node]) {
        for n in ns {
            self.node(n)
        }
    }
    pub(super) fn node(&mut self, n: &Node) {
        let (k, s): (_, &str) = match n {
            Node::Element { tag, .. } => (1, tag),
            Node::When { .. } => (2, ""),
            Node::Match { .. } => (3, ""),
            Node::Each { var, .. } => (4, var),
            Node::Use { name, .. } => (5, name),
            Node::Children { .. } => (6, ""),
            Node::Empty(_) => (7, ""),
            Node::Let { .. } => (8, ""),
            Node::WithStyle { .. } => (9, ""),
            Node::MatchArms { .. } => (10, ""),
            Node::Section { .. } => (11, ""),
            _ => (12, ""),
        };
        self.begin(k, s, n.span());
        self.w[self.parent as usize + 5] = super::metadata(n) as u32;
        if let Node::Element { tag, .. } = n {
            self.w[self.parent as usize + 6] = crate::is_module_tag(tag) as u32;
        }
        match n {
            Node::Element {
                attrs, positional, ..
            } => {
                self.attrs(attrs);
                for x in positional {
                    self.expr(x)
                }
            }
            Node::Use { args, .. } => self.attrs(args),
            Node::When { cond, .. } => self.expr(cond),
            Node::Each { list, .. } => self.expr(list),
            Node::Match { subject, .. } => self.expr(subject),
            _ => {}
        }
        for (ns, binds) in n.scoped_child_lists() {
            self.begin(15, "", Span::default());
            self.w[self.parent as usize + 5] = u32::from(!binds.is_empty());
            self.nodes(ns);
            self.end();
        }
        self.end();
    }
}
use crate::routes::NavPlace;
use contract_syntax::{Component, FnDecl, Stmt};
use contract_types::Checked;
impl Tree {
    pub(super) fn list(&mut self, ns: &[Node]) {
        self.begin(15, "", Span::default());
        self.nodes(ns);
        self.end();
    }
    fn block(&mut self, body: &[Stmt], names: &[&str]) {
        self.begin(60, "", Span::default());
        for n in names {
            self.leaf(61, n)
        }
        for s in body {
            match s {
                Stmt::Let { name, expr, span }
                | Stmt::Assign {
                    target: name,
                    expr,
                    span,
                } => {
                    self.begin(
                        if matches!(s, Stmt::Let { .. }) {
                            62
                        } else {
                            63
                        },
                        name,
                        *span,
                    );
                    self.expr(expr);
                }
                Stmt::Command { name, args, span }
                | Stmt::Send {
                    target: name,
                    args,
                    span,
                    ..
                } => {
                    self.begin(
                        if matches!(s, Stmt::Command { .. }) {
                            64
                        } else {
                            65
                        },
                        name,
                        *span,
                    );
                    for e in args {
                        self.expr(e)
                    }
                }
                Stmt::Call { action, body, .. } => {
                    self.begin(66, action, Span::default());
                    self.block(body, &[]);
                }
                Stmt::If {
                    cond,
                    then,
                    otherwise,
                    ..
                } => {
                    self.begin(67, "", Span::default());
                    self.expr(cond);
                    self.block(then, &[]);
                    self.block(otherwise, &[]);
                }
                Stmt::Match {
                    subject,
                    some,
                    none,
                    ..
                } => {
                    self.begin(68, "", Span::default());
                    self.expr(subject);
                    self.block(&some.1, &[&some.0]);
                    self.block(none, &[]);
                }
                Stmt::MatchArms {
                    subject,
                    outcome,
                    arms,
                    ..
                } => {
                    self.begin(69, "", Span::default());
                    self.expr(subject);
                    if let Some(e) = outcome.as_ref().and_then(|x| x.gate.as_ref()) {
                        self.expr(e)
                    }
                    for arm in arms {
                        let names = arm.pattern.bindings();
                        self.block(
                            &arm.body,
                            &names.iter().map(|x| x.as_str()).collect::<Vec<_>>(),
                        );
                    }
                }
                _ => self.begin(70, "", Span::default()),
            }
            self.end();
        }
        self.end();
    }
    pub(super) fn app(&mut self, c: &Component, fns: &[FnDecl]) {
        self.list(&c.view);
        for (k, bindings) in [(50, &c.states), (51, &c.derives), (52, &c.provides)] {
            for b in bindings {
                self.begin(k, &b.name, b.span);
                self.expr(&b.expr);
                self.end();
            }
        }
        for r in &c.resources {
            self.begin(53, &r.name, r.span);
            self.w[self.parent as usize + 5] = r.transient as u32 + 2 * r.keep as u32;
            self.w[self.parent as usize + 6] =
                u32::try_from(r.identity.unwrap_or(r.args.len())).unwrap();
            self.leaf(54, &r.source);
            for e in &r.args {
                self.expr(e)
            }
            self.end();
        }
        for f in fns {
            self.begin(55, &f.name, Span::default());
            for p in &f.params {
                self.leaf(56, &p.name)
            }
            self.expr(&f.body);
            self.end();
        }
        for a in &c.actions {
            self.begin(57, &a.name, a.span);
            for p in &a.params {
                self.leaf(61, &p.name)
            }
            self.block(&a.body, &[]);
            self.end();
        }
        for p in &c.persist {
            self.leaf(58, &p.name)
        }
        for m in &c.mutations {
            self.leaf(59, &m.name)
        }
        for t in &c.tasks {
            self.leaf(71, &t.timer.1)
        }
        for m in &c.mutations {
            if let Some((action, _)) = &m.then {
                self.leaf(72, action)
            }
        }
        for s in &c.sequences {
            if let Some((action, _)) = &s.ended {
                self.leaf(73, action)
            }
        }
    }
    // Responses of routes.rs, a separate producer. Preserve rejected transitions.
    fn places(&mut self, ns: &[Node], mut i: usize, place: &NavPlace, first: bool) {
        for (j, n) in ns.iter().enumerate() {
            let mut next = None;
            if let Node::Element {
                tag,
                attrs,
                children,
                span,
                ..
            } = n
            {
                next = place
                    .enter(first && j == 0, tag, attrs, children, *span)
                    .ok();
                self.w[i + 6] = if next.is_none() {
                    2
                } else {
                    place.is_route(attrs) as u32
                };
            }
            let mut pos = i + 12;
            for (list, _) in n.scoped_child_lists() {
                while self.w[pos] != 15 {
                    pos = self.w[pos + 1] as usize
                }
                self.places(list, pos + 12, next.as_ref().unwrap_or(place), false);
                pos = self.w[pos + 1] as usize;
            }
            i = self.w[i + 1] as usize;
        }
    }
    pub(super) fn checked(&mut self, c: &Checked<'_>, op: u32) {
        let root = &c.expanded.root;
        if op == 3 || op == 6 {
            self.list(&root.view);
            if op == 6 {
                self.places(&root.view, 24, &NavPlace::Outside, true);
                for s in &c.file.styles {
                    self.begin(16, &s.name, Span::default());
                    self.attrs(&s.attrs);
                    self.end();
                }
            }
            return;
        }
        self.app(root, &c.file.fns);
        if let Some(decl) = &c.file.routes {
            self.leaf(74, &decl.slot)
        }
        if op == 9 {
            for component in &c.file.components {
                self.begin(75, "", Span::default());
                self.nodes(&component.view);
                self.end();
            }
        }
        if op == 10 {
            for n in c.types.shapes.fns.keys() {
                self.leaf(76, n)
            }
            if let Some(table) = &c.types.shapes.routes {
                for route in table.chain("/") {
                    self.leaf(77, &route.name)
                }
                // Lookup answers by expression occurrence. The K visitor
                // selects valid location shapes before reading the answer.
                let mut queries = Vec::new();
                for i in (12..self.w.len()).step_by(12) {
                    if self.w[i] != 30 && self.w[i] != 36 {
                        continue;
                    }
                    let text = |x: usize| {
                        let b = self.w[x + 3] as usize;
                        std::str::from_utf8(&self.t[b..b + self.w[x + 4] as usize]).unwrap()
                    };
                    let url = if self.w[i] == 30 {
                        text(i).to_owned()
                    } else {
                        let mut args = Vec::new();
                        let mut x = i + 12;
                        while x < (self.w[i + 1] as usize) {
                            args.push(text(x));
                            x = self.w[x + 1] as usize;
                        }
                        let Some((route, args)) = args.split_first() else {
                            continue;
                        };
                        let Ok(u) = table.path(route, args) else {
                            continue;
                        };
                        u
                    };
                    if let Some(m) = table.matches(&url) {
                        queries.push((i, m.name))
                    }
                }
                for (i, name) in queries {
                    self.w[i + 5] = u32::try_from(self.w.len()).expect("route offset exceeds u32");
                    self.leaf(78, &name)
                }
            }
        }
    }
}

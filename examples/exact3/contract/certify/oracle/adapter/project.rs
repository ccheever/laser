use contract_syntax::{Action, BinOp, Expr, Stmt, TemplatePart, TypeExpr, UnOp};
struct Tape {
    cells: Vec<u32>,
    texts: Vec<u8>,
    raw: Vec<u8>,
}
impl Tape {
    fn new(op: u32) -> Self {
        let mut cells = vec![0; 80];
        cells[64] = op;
        Self {
            cells,
            texts: vec![],
            raw: vec![],
        }
    }
    fn row(&mut self, data: &[u32]) -> u32 {
        let p = u32::try_from(self.cells.len()).unwrap();
        self.cells.extend_from_slice(data);
        p
    }
    fn list(&mut self, it: impl IntoIterator<Item = u32>) -> u32 {
        let a = self.row(&[0]);
        self.cells.extend(it);
        self.cells[a as usize] = self.cells.len() as u32 - a - 1;
        a
    }
    fn text(&mut self, s: &str) -> u32 {
        let a = self.row(&[u32::try_from(s.len()).unwrap()]);
        self.cells.resize(self.cells.len() + s.len(), 0);
        self.texts.extend(a.to_le_bytes());
        self.texts.extend(s.as_bytes());
        a
    }
    fn strings<'a>(&mut self, it: impl IntoIterator<Item = &'a str>) -> u32 {
        let ids = it.into_iter().map(|n| self.text(n)).collect::<Vec<_>>();
        self.list(ids)
    }
    fn finish(mut self) -> Vec<u8> {
        self.cells[63] = u32::try_from(self.cells.len() * 4 + self.texts.len()).unwrap();
        let n = u32::try_from(self.cells.len()).unwrap();
        self.cells[0] = 0;
        let mut v = self
            .cells
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>();
        v[..4].copy_from_slice(&n.to_le_bytes());
        v.extend(self.texts);
        v.extend(self.raw);
        v
    }
    fn expr(&mut self, e: &Expr) -> u32 {
        let (tag, x, y) = match e {
            Expr::Number(n, _) => (1, n.to_bits() as u32, (n.to_bits() >> 32) as u32),
            Expr::Str(s, _) => (2, self.text(s), 0),
            Expr::Bool(b, _) => (3, *b as u32, 0),
            Expr::None(_) => (4, 0, 0),
            Expr::Some(..) => (5, 0, 0),
            Expr::Typed(..) => (6, 0, 0),
            Expr::ParseId { .. } => (7, 0, 0),
            Expr::Ident(n, _) => (8, self.text(n), 0),
            Expr::Unary(op, ..) => (9, matches!(op, UnOp::Not) as u32, 0),
            Expr::Binary(op, ..) => (
                10,
                match op {
                    BinOp::Add => 0,
                    BinOp::Sub => 1,
                    BinOp::Mul => 2,
                    BinOp::Div => 3,
                    BinOp::Rem => 4,
                    BinOp::Eq => 5,
                    BinOp::Ne => 6,
                    BinOp::Lt => 7,
                    BinOp::Le => 8,
                    BinOp::Gt => 9,
                    BinOp::Ge => 10,
                    BinOp::And => 11,
                    BinOp::Or => 12,
                },
                0,
            ),
            Expr::Ternary(..) => (11, 0, 0),
            Expr::Call(n, ..) => (12, self.text(n), 0),
            Expr::List(..) => (13, 0, 0),
            Expr::EnumVariant {
                enum_name, variant, ..
            } => (14, self.text(enum_name), self.text(variant)),
            Expr::Template(parts, _) => {
                let parts = parts
                    .iter()
                    .map(|p| match p {
                        TemplatePart::Text(s) => self.text(s),
                        TemplatePart::Expr(_) => 0,
                    })
                    .collect::<Vec<_>>();
                (15, self.list(parts), 0)
            }
            _ => (16, 0, 0),
        };
        let mut children = vec![];
        let mut scopes = vec![];
        for (c, b) in e.scoped_operands() {
            children.push(self.expr(c));
            scopes.push(self.strings(b.iter()));
        }
        let a = self.list(children);
        let b = self.list(scopes);
        self.row(&[tag, x, y, a, b])
    }
    fn exprs(&mut self, es: &[Expr]) -> u32 {
        let xs = es.iter().map(|e| self.expr(e)).collect::<Vec<_>>();
        self.list(xs)
    }
    fn stmts(&mut self, ss: &[Stmt]) -> u32 {
        let mut xs = vec![];
        for s in ss {
            let item = match s {
                Stmt::Let { name, expr, .. } => [1, self.text(name), self.expr(expr), 0, 0],
                Stmt::Assign { target, expr, .. } => [2, self.text(target), self.expr(expr), 0, 0],
                Stmt::If {
                    cond,
                    then,
                    otherwise,
                    ..
                } => [
                    3,
                    0,
                    self.expr(cond),
                    self.stmts(then),
                    self.stmts(otherwise),
                ],
                Stmt::Command { name, args, .. } => [4, self.text(name), self.exprs(args), 0, 0],
                Stmt::Send {
                    target,
                    source,
                    args,
                    ..
                } => [5, self.text(target), self.exprs(args), self.text(source), 0],
                Stmt::Refresh { target, .. } => [6, self.text(target), 0, 0, 0],
                Stmt::Call {
                    action, args, body, ..
                } => [7, self.text(action), self.exprs(args), self.stmts(body), 0],
                Stmt::Match { some, none, .. } => {
                    let arms = [self.stmts(&some.1), self.stmts(none)];
                    [8, 0, 0, self.list(arms), 0]
                }
                Stmt::MatchArms { arms, .. } => {
                    let arms = arms.iter().map(|a| self.stmts(&a.body)).collect::<Vec<_>>();
                    [9, 0, 0, self.list(arms), 0]
                }
                Stmt::More { .. } => [10, 0, 0, 0, 0],
                Stmt::Retry { .. } => [11, 0, 0, 0, 0],
            };
            xs.push(self.row(&item));
        }
        self.list(xs)
    }
    fn action(&mut self, a: &Action) -> u32 {
        let name = self.text(&a.name);
        let params = a
            .params
            .iter()
            .map(|p| {
                let n = self.text(&p.name);
                let ty = match &p.ty {
                    None => 0,
                    Some(TypeExpr::Named(n, _)) => self.text(n),
                    Some(_) => 1,
                };
                self.row(&[n, ty])
            })
            .collect::<Vec<_>>();
        let ps = self.list(params);
        let body = self.stmts(&a.body);
        let reqs = a
            .requires
            .iter()
            .map(|r| self.expr(&r.expr))
            .collect::<Vec<_>>();
        let rs = self.list(reqs);
        self.row(&[name, ps, body, rs])
    }
}
use contract_syntax::{Component, Expanded, Node, PropertyDecl, PropertyForm, PropertyKind};
use std::collections::BTreeSet;
impl Tape {
    fn component(&mut self, c: &Component) -> u32 {
        let mut states = vec![];
        let mut actions = vec![];
        let mut derives = vec![];
        let mut mutations = vec![];
        let mut tasks = vec![];
        let mut attrs = vec![];
        let mut seq = vec![];
        for s in &c.states {
            let row = [self.text(&s.name), self.expr(&s.expr)];
            states.push(self.row(&row));
        }
        for a in &c.actions {
            actions.push(self.action(a));
        }
        for d in &c.derives {
            let row = [self.text(&d.name), self.expr(&d.expr)];
            derives.push(self.row(&row));
        }
        for m in &c.mutations {
            let row = [
                self.text(&m.name),
                m.then.as_ref().map_or(0, |(s, _)| self.text(s)),
                (m.mode == contract_syntax::MutationMode::Queue) as u32,
            ];
            mutations.push(self.row(&row));
        }
        for t in &c.tasks {
            let row = [self.text(&t.name), self.text(&t.timer.1)];
            tasks.push(self.row(&row));
        }
        for s in &c.sequences {
            let row = [
                self.text(&s.name),
                s.ended.as_ref().map_or(0, |(n, _)| self.text(n)),
            ];
            seq.push(self.row(&row));
        }
        for node in Node::walk(&c.view) {
            if let Node::Element { attrs: fields, .. } = node {
                for field in fields {
                    attrs.push(self.expr(&field.value));
                }
            }
        }
        let row = [
            self.list(states),
            self.list(actions),
            self.list(derives),
            self.strings(c.persist.iter().map(|p| p.name.as_str())),
            self.list(mutations),
            self.list(tasks),
            self.strings(c.tools.iter().map(|t| t.action.0.as_str())),
            self.list(attrs),
            self.list(seq),
        ];
        self.row(&row)
    }
}
fn request(
    e: &Expanded,
    c: &Component,
    p: &PropertyDecl,
    caps: &BTreeSet<String>,
    limit: usize,
    op: u32,
) -> Vec<u8> {
    let mut t = Tape::new(op);
    t.cells[65] = t.component(c);
    let mut doc = Footprint(vec![0]);
    let root = doc.open(0, 255, "");
    t.cells[66] = doc.component(root, &e.root, true);
    t.cells[76] = doc.component(root, c, false);
    t.cells[77] = doc.open(
        root,
        103,
        match &p.kind {
            PropertyKind::After(n) => n,
            _ => "",
        },
    );
    doc.close(t.cells[77]);
    t.cells[67] = t.text(&p.name);
    t.cells[68] = match &p.kind {
        PropertyKind::Always => 0,
        PropertyKind::After(n) => {
            t.cells[69] = t.text(n);
            1
        }
        PropertyKind::Clock => 2,
        PropertyKind::NeverRefuses => 3,
    };
    let mut lines = vec![];
    for l in &p.lines {
        let row = match &l.form {
            PropertyForm::OnlyWrites(xs) => [1, t.strings(xs.iter().map(String::as_str))],
            PropertyForm::Expr(e) => {
                let read = doc.open(root, 95, "");
                doc.expr(read, e);
                doc.close(read);
                let expr = t.expr(e);
                lines.push(t.row(&[2, expr, read]));
                continue;
            }
            _ => [0, 0],
        };
        lines.push(t.row(&row));
    }
    t.cells[70] = t.list(lines);
    t.cells[71] = t.strings(caps.iter().map(String::as_str));
    c.put(&mut t.raw);
    t.cells[72] = t.raw.len().try_into().unwrap();
    p.put(&mut t.raw);
    doc.close(root);
    t.cells[75] = t.raw.len().try_into().unwrap();
    t.raw.extend(doc.0);
    t.cells[73] = limit as u32;
    t.cells[74] = ((limit as u64) >> 32) as u32;
    t.finish()
}
fn requirement(c: &Component, a: &Action) -> Vec<u8> {
    let mut t = Tape::new(1);
    t.cells[65] = t.component(c);
    t.cells[66] = t.action(a);
    t.finish()
}

// The analyze port borrows a preorder tree with u32 parent and end offsets.
// Project only fields consumed by ca_read_set and ca_action. No decisions
// about reads, calls, visits, cycles or allowed writes are made here.
struct Footprint(Vec<u8>);
impl Footprint {
    fn open(&mut self, parent: u32, tag: u8, name: &str) -> u32 {
        let start = u32::try_from(self.0.len()).unwrap();
        self.0.push(tag);
        for n in [parent, 0, 0, 0, name.len().try_into().unwrap(), 0] {
            self.0.extend(n.to_le_bytes());
        }
        self.0.extend(name.as_bytes());
        start
    }
    fn close(&mut self, i: u32) {
        let size = u32::try_from(self.0.len()).unwrap();
        self.0[i as usize + 5..i as usize + 9].copy_from_slice(&size.to_le_bytes());
    }
    fn leaf(&mut self, parent: u32, tag: u8, name: &str) {
        let i = self.open(parent, tag, name);
        self.close(i)
    }
    fn expr(&mut self, parent: u32, e: &Expr) {
        let i = match e {
            Expr::Ident(n, _) => self.open(parent, 56, n),
            _ => self.open(parent, 55, ""),
        };
        for (child, bindings) in e.scoped_operands() {
            let scope = self.open(i, 55, "");
            for b in bindings.iter() {
                self.leaf(scope, 52, b);
            }
            self.expr(scope, child);
            self.close(scope);
        }
        self.close(i);
    }
    fn body(&mut self, parent: u32, body: &[Stmt]) {
        for s in body {
            let (tag, name): (_, &str) = match s {
                Stmt::Let { name, .. } => (40, name),
                Stmt::Assign { target, .. } => (41, target),
                Stmt::Command { name, .. } => (42, name),
                Stmt::Send { target, .. } => (43, target),
                Stmt::Refresh { target, .. } => (44, target),
                Stmt::More { target, .. } => (45, target),
                Stmt::Retry { target, .. } => (46, target),
                Stmt::If { .. } => (47, ""),
                Stmt::Match { .. } => (48, ""),
                Stmt::MatchArms { .. } => (49, ""),
                Stmt::Call { action, .. } => (50, action),
            };
            let i = self.open(parent, tag, name);
            match s {
                Stmt::Call { body, .. } => {
                    self.leaf(i, 53, "");
                    self.body(i, body)
                }
                Stmt::If {
                    then, otherwise, ..
                } => {
                    self.body(i, then);
                    self.body(i, otherwise)
                }
                Stmt::Match { some, none, .. } => {
                    self.body(i, &some.1);
                    self.body(i, none)
                }
                Stmt::MatchArms { arms, .. } => {
                    for arm in arms {
                        self.body(i, &arm.body)
                    }
                }
                _ => {}
            }
            self.close(i)
        }
    }
    fn component(&mut self, parent: u32, c: &Component, expanded: bool) -> u32 {
        let i = self.open(parent, if expanded { 5 } else { 4 }, &c.name);
        for s in &c.states {
            self.leaf(i, 8, &s.name);
        }
        for m in &c.mutations {
            let j = self.open(i, 10, &m.name);
            if let Some((n, _)) = &m.then {
                self.leaf(j, 24, n);
            }
            if m.mode == contract_syntax::MutationMode::Queue {
                self.leaf(j, 27, "");
            }
            self.close(j);
        }
        if expanded {
            for t in &c.tasks {
                let j = self.open(i, 15, &t.name);
                self.leaf(j, 18, &t.timer.1);
                self.close(j);
            }
            for s in &c.sequences {
                let j = self.open(i, 17, &s.name);
                if let Some((n, _)) = &s.ended {
                    self.leaf(j, 18, n);
                }
                self.close(j);
            }
            for a in &c.actions {
                let j = self.open(i, 20, &a.name);
                self.body(j, &a.body);
                self.close(j);
            }
        } else {
            for d in &c.derives {
                let j = self.open(i, 9, &d.name);
                self.expr(j, &d.expr);
                self.close(j);
            }
        }
        self.close(i);
        i
    }
}

// Field values in declaration order for debug.lsrk, which renders the
// derived Debug text from debug_schema.lsrk. tape.inc is generated by
// oracle/debug_gen.py; these impls cover the leaves and containers.
trait Put {
    fn put(&self, w: &mut Vec<u8>);
}
fn put_word(w: &mut Vec<u8>, x: u32) {
    w.extend(x.to_le_bytes());
}
impl Put for String {
    fn put(&self, w: &mut Vec<u8>) {
        put_word(w, u32::try_from(self.len()).unwrap());
        w.extend(self.as_bytes());
    }
}
impl Put for f64 {
    fn put(&self, w: &mut Vec<u8>) {
        let x = self.to_bits();
        put_word(w, x as u32);
        put_word(w, (x >> 32) as u32);
    }
}
impl Put for usize {
    fn put(&self, w: &mut Vec<u8>) {
        let x = *self as u64;
        put_word(w, x as u32);
        put_word(w, (x >> 32) as u32);
    }
}
impl Put for u32 {
    fn put(&self, w: &mut Vec<u8>) {
        put_word(w, *self);
    }
}
impl Put for std::num::NonZeroU32 {
    fn put(&self, w: &mut Vec<u8>) {
        put_word(w, self.get());
    }
}
impl Put for bool {
    fn put(&self, w: &mut Vec<u8>) {
        put_word(w, *self as u32);
    }
}
impl Put for contract_syntax::Span {
    fn put(&self, w: &mut Vec<u8>) {
        for x in [self.line, self.col, self.end_col, self.source_id] {
            put_word(w, x);
        }
    }
}
impl<T: Put> Put for Vec<T> {
    fn put(&self, w: &mut Vec<u8>) {
        put_word(w, u32::try_from(self.len()).unwrap());
        self.iter().for_each(|x| x.put(w));
    }
}
impl<T: Put> Put for Option<T> {
    fn put(&self, w: &mut Vec<u8>) {
        put_word(w, self.is_some() as u32);
        self.iter().for_each(|x| x.put(w));
    }
}
impl<T: Put> Put for Box<T> {
    fn put(&self, w: &mut Vec<u8>) {
        (**self).put(w);
    }
}
impl<A: Put, B: Put> Put for (A, B) {
    fn put(&self, w: &mut Vec<u8>) {
        self.0.put(w);
        self.1.put(w);
    }
}
impl<A: Put, B: Put, C: Put> Put for (A, B, C) {
    fn put(&self, w: &mut Vec<u8>) {
        self.0.put(w);
        self.1.put(w);
        self.2.put(w);
    }
}
include!("tape.inc");

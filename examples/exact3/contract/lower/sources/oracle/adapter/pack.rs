use contract_syntax::{SourceDecl, SourceWord, Span, Stmt};

#[derive(Default)]
pub(crate) struct Pack {
    pub data: Vec<u8>,
    pub rows: Vec<u32>,
    pub spans: Vec<Span>,
}
impl Pack {
    pub fn text(&mut self, s: &str) -> [u32; 2] {
        let start = count(self.data.len());
        count(self.data.len().checked_add(s.len()).unwrap());
        self.data.extend_from_slice(s.as_bytes());
        [start, count(s.len())]
    }
    pub fn lines(&mut self, decl: &SourceDecl) {
        for line in &decl.lines {
            let [at, n] = self.text(&line.key);
            self.rows
                .extend([at, n, line.span.line, crate::pack::count(line.words.len())]);
            for i in 0..4 {
                let (kind, value) = match line.words.get(i) {
                    None => (0, ""),
                    Some(SourceWord::Bare(v)) => (0, v.as_str()),
                    Some(SourceWord::Quoted(v)) => (1, v.as_str()),
                    Some(SourceWord::Number(v)) => (2, v.as_str()),
                };
                let [a, b] = self.text(value);
                self.rows.extend([kind, a, b]);
            }
        }
    }
    pub fn statements(&mut self, body: &[Stmt]) {
        for s in body {
            let (kind, source, target, span) = match s {
                Stmt::Command { name, span, .. } => (2, name.as_str(), "", span),
                Stmt::Send {
                    source,
                    target,
                    span,
                    ..
                } => (1, source.as_str(), target.as_str(), span),
                Stmt::Call { action, span, .. } => (3, "", action.as_str(), span),
                Stmt::If {
                    then, otherwise, ..
                } => {
                    self.statements(then);
                    self.statements(otherwise);
                    continue;
                }
                Stmt::Match { some, none, .. } => {
                    self.statements(&some.1);
                    self.statements(none);
                    continue;
                }
                Stmt::MatchArms { arms, .. } => {
                    for a in arms {
                        self.statements(&a.body)
                    }
                    continue;
                }
                _ => continue,
            };
            let [a, b] = self.text(source);
            let [c, d] = self.text(target);
            self.spans.push(*span);
            self.rows.extend([kind, a, b, c, d]);
            if let Stmt::Call { body, .. } = s {
                self.statements(body);
            }
        }
    }
}
pub fn ty(t: &contract_types::Ty) -> u32 {
    use contract_types::Ty::*;
    match t {
        Enum(_) => 0,
        Id(..) => 1,
        TaggedEnum(_) => 2,
        Number => 3,
        String => 4,
        Bool => 5,
        Unit => 6,
        Option(_) => 7,
        List(_) => 8,
        BoundedList(..) => 9,
        Record(_) => 10,
        Action(_) => 11,
        Unknown => 12,
    }
}
impl Pack {
    pub fn actions(&mut self, root: &contract_syntax::Component) {
        for a in &root.actions {
            let r = self.text(&a.name);
            self.rows.extend(r);
        }
    }
    pub fn options(&mut self, t: &contract_syntax::Task) {
        use contract_syntax::Expr;
        for (k, v, _) in &t.options {
            let [a, b] = self.text(k);
            let (tag, name, bits) = match v {
                Expr::Number(x, _) => (2, "", x.to_bits()),
                Expr::Ident(n, _) => (1, n.as_str(), 0),
                _ => (0, "", 0),
            };
            let [c, d] = self.text(name);
            self.rows.extend([
                a,
                b,
                tag,
                c,
                d,
                u32::try_from(bits & 0xffff_ffff).unwrap(),
                u32::try_from(bits >> 32).unwrap(),
            ]);
        }
    }
}
impl Pack {
    pub fn tools(
        &mut self,
        file: &contract_syntax::File,
        root: &contract_syntax::Component,
        types: &[contract_types::Ty],
    ) -> [u32; 4] {
        let mut actions = vec![];
        for a in &root.actions {
            actions.extend(self.text(&a.name));
            actions.push(crate::pack::count(self.spans.len()));
            self.statements(&a.body);
            actions.push(crate::pack::count(self.spans.len()));
        }
        let body = std::mem::replace(&mut self.rows, actions);
        let x = self.rows.len();
        for m in &root.mutations {
            let r = self.text(&m.name);
            let s = self.text(m.then.as_ref().map_or("", |t| t.0.as_str()));
            self.rows.extend(r);
            self.rows.extend(s);
        }
        let y = self.rows.len();
        for (d, t) in root.derives.iter().zip(types) {
            let r = self.text(&d.name);
            self.rows.extend(r);
            self.rows.push(ty(t));
        }
        let z = self.rows.len();
        self.rows.extend(body);
        let end = self.rows.len();
        for (i, c) in std::iter::once(root)
            .chain(file.components.iter().skip(1))
            .enumerate()
        {
            for t in &c.tools {
                let r = self.text(&t.name);
                let a = self.text(&t.action.0);
                self.rows.extend(r);
                self.rows.extend(a);
                self.rows.extend([t.consequence as u32, count(i)]);
            }
        }
        [count(x), count(y), count(z), count(end)]
    }
}
impl Pack {
    pub fn params(&mut self, decl: &SourceDecl, params: &[contract_types::Ty]) {
        for (p, t) in decl.params.iter().zip(params) {
            let r = self.text(&p.name);
            let d = self.text(&t.to_string());
            self.rows.extend(r);
            self.rows.push(ty(t));
            self.rows.extend(d);
        }
    }
}

pub(crate) fn try_count(n: usize) -> Option<u32> {
    u32::try_from(n).ok().filter(|v| *v != u32::MAX)
}

pub(crate) fn count(n: usize) -> u32 {
    try_count(n).expect("source table exceeds K count range")
}

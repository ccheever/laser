use contract_syntax::{Expr, File, Node, Stmt};

// The syntax owner lends every call in a root, plus where the root
// occurs. K decides which sections are executable and their order.
#[derive(Default)]
pub struct Calls<'a> {
    pub words: Vec<u32>,
    pub names: String,
    pub refs: Vec<&'a Expr>,
}
impl<'a> Calls<'a> {
    fn root(&mut self, section: u32, e: &'a Expr) {
        for item in e.walk() {
            if let Expr::Call(n, _, _) = item {
                self.words
                    .extend([section, self.names.len() as u32, n.len() as u32]);
                self.names.push_str(n);
                self.refs.push(item);
            }
        }
    }
    fn body(&mut self, body: &'a [Stmt]) {
        for s in body {
            match s {
                Stmt::Let { expr, .. } | Stmt::Assign { expr, .. } => self.root(5, expr),
                Stmt::Command { args, .. } | Stmt::Send { args, .. } => {
                    for arg in args {
                        self.root(5, arg)
                    }
                }
                Stmt::If {
                    cond,
                    then,
                    otherwise,
                    ..
                } => {
                    self.root(5, cond);
                    self.body(then);
                    self.body(otherwise)
                }
                Stmt::Match {
                    subject,
                    some,
                    none,
                    ..
                } => {
                    self.root(5, subject);
                    self.body(&some.1);
                    self.body(none)
                }
                Stmt::MatchArms {
                    subject,
                    outcome,
                    arms,
                    ..
                } => {
                    self.root(5, subject);
                    if let Some(g) = outcome.as_ref().and_then(|o| o.gate.as_ref()) {
                        self.root(5, g)
                    }
                    for arm in arms {
                        self.body(&arm.body)
                    }
                }
                Stmt::Call { args, body, .. } => {
                    for arg in args {
                        self.root(5, arg)
                    }
                    self.body(body)
                }
                Stmt::Refresh { .. } | Stmt::Retry { .. } | Stmt::More { .. } => {}
            }
        }
    }
    pub fn new(f: &'a File) -> Self {
        let mut v = Self::default();
        if let Some(r) = &f.routes {
            for attr in &r.fields {
                v.root(10, &attr.value)
            }
            for row in &r.rows {
                if let Some(g) = &row.guard {
                    v.root(11, &g.condition)
                }
                for attr in &row.fields {
                    v.root(2, &attr.value)
                }
            }
        }
        for item in &f.fns {
            v.root(1, &item.body)
        }
        for c in f.components.iter().chain(&f.members) {
            v.words.extend([0, 0, 0]);
            for node in Node::walk(&c.view) {
                for e in node.exprs() {
                    v.root(9, e)
                }
            }
            for a in &c.actions {
                v.body(&a.body)
            }
            for x in &c.provides {
                v.root(3, &x.expr)
            }
            for x in &c.derives {
                v.root(2, &x.expr)
            }
            for x in &c.states {
                v.root(1, &x.expr)
            }
            for x in &c.tools {
                for e in x.returns.iter().chain(&x.fails).chain(&x.available) {
                    v.root(8, e)
                }
            }
            for x in &c.sequences {
                v.root(7, &x.tracks);
                for e in x.gate.iter().chain(&x.key) {
                    v.root(7, e)
                }
                for (_, e, _) in &x.options {
                    v.root(7, e)
                }
            }
            for x in &c.tasks {
                v.root(6, &x.timer.0);
                for e in x.gate.iter().chain(&x.key) {
                    v.root(6, e)
                }
                for (_, e, _) in &x.options {
                    v.root(6, e)
                }
            }
            for x in &c.resources {
                for e in &x.args {
                    v.root(4, e)
                }
                if let Some(e) = &x.gate {
                    v.root(4, e)
                }
                if let Some(p) = &x.pages {
                    v.root(4, &p.next)
                }
                if let Some(p) = &x.placeholder {
                    for e in &p.args {
                        v.root(4, e)
                    }
                }
                if let Some(it) = &x.each {
                    v.root(4, &it.list);
                    if let Some(e) = &it.key {
                        v.root(4, e)
                    }
                }
            }
        }
        v
    }
}

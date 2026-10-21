//! Lexical free names used to bind session roots without inspecting literal text.
use laser_syntax::ast::*;
use std::collections::BTreeSet;

pub(crate) fn free_names(body: &Block) -> BTreeSet<String> {
    let mut names = Names {
        scopes: vec![BTreeSet::new()],
        free: BTreeSet::new(),
    };
    names.block(body);
    names.free
}
struct Names {
    scopes: Vec<BTreeSet<String>>,
    free: BTreeSet<String>,
}
impl Names {
    fn reference(&mut self, name: &str) {
        if !self.scopes.iter().rev().any(|s| s.contains(name)) {
            self.free.insert(name.into());
        }
    }
    fn bind(&mut self, name: &str) {
        self.scopes.last_mut().unwrap().insert(name.into());
    }
    fn pattern(&mut self, pat: &Pattern) {
        match &pat.kind {
            PatternKind::Binding { name, sub } => {
                self.bind(&name.name);
                if let Some(p) = sub {
                    self.pattern(p);
                }
            }
            PatternKind::Tuple(ps) | PatternKind::TupleStruct { fields: ps, .. } => {
                for p in ps {
                    self.pattern(p);
                }
            }
            PatternKind::Record { fields, .. } => {
                for f in fields {
                    if let Some(p) = &f.pat {
                        self.pattern(p);
                    } else {
                        self.bind(&f.name.name);
                    }
                }
            }
            _ => (),
        }
    }
    fn block(&mut self, body: &Block) {
        self.scopes.push(BTreeSet::new());
        for stmt in &body.stmts {
            match &stmt.kind {
                StmtKind::Let { pat, init, .. } => {
                    self.expr(init);
                    self.pattern(pat);
                }
                StmtKind::Using { name, init } => {
                    self.expr(init);
                    self.bind(&name.name);
                }
                StmtKind::Expr(e) => self.expr(e),
                StmtKind::Assign { target, value, .. } => {
                    self.expr(target);
                    self.expr(value);
                }
                StmtKind::Assert { cond, message } => {
                    self.expr(cond);
                    if let Some(e) = message {
                        self.expr(e);
                    }
                }
                StmtKind::Region { name, body } => {
                    self.scopes.push(BTreeSet::new());
                    self.bind(&name.name);
                    self.block(body);
                    self.scopes.pop();
                }
                StmtKind::Provide { bindings, body } => {
                    for b in bindings {
                        self.expr(&b.value);
                    }
                    self.scopes.push(BTreeSet::new());
                    for b in bindings {
                        self.bind(&b.name.name);
                    }
                    self.block(body);
                    self.scopes.pop();
                }
            }
        }
        self.scopes.pop();
    }
    fn expr(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::RecordUpdate { base, fields } => {
                self.expr(base);
                for field in fields {
                    if let Some(value) = &field.value {
                        self.expr(value);
                    } else {
                        self.reference(&field.name.name);
                    }
                }
            }
            ExprKind::Path(p) => {
                if let Some(s) = p.segments.first() {
                    self.reference(&s.name.name);
                }
            }
            ExprKind::Record { fields, .. } => {
                for f in fields {
                    if let Some(e) = &f.value {
                        self.expr(e);
                    } else {
                        self.reference(&f.name.name);
                    }
                }
            }
            ExprKind::Template(parts) => {
                for p in parts {
                    if let TemplatePart::Expr(e) = p {
                        self.expr(e);
                    }
                }
            }
            ExprKind::Field { base, .. }
            | ExprKind::Unary { expr: base, .. }
            | ExprKind::Try(base)
            | ExprKind::Await(base)
            | ExprKind::Cast { expr: base, .. } => self.expr(base),
            ExprKind::Index { base, index } => {
                self.expr(base);
                self.expr(index);
            }
            ExprKind::Call { callee, args } => {
                self.expr(callee);
                for e in args {
                    self.expr(e);
                }
            }
            ExprKind::MethodCall { receiver, args, .. } => {
                self.expr(receiver);
                for e in args {
                    self.expr(e);
                }
            }
            ExprKind::Tuple(es) | ExprKind::List(es) => {
                for e in es {
                    self.expr(e);
                }
            }
            ExprKind::Binary { lhs, rhs, .. }
            | ExprKind::Range {
                lo: lhs, hi: rhs, ..
            } => {
                self.expr(lhs);
                self.expr(rhs);
            }
            ExprKind::Block(b)
            | ExprKind::Async(b)
            | ExprKind::Unsafe(b)
            | ExprKind::Loop { body: b, .. } => self.block(b),
            ExprKind::If { cond, then, else_ } => {
                self.expr(cond);
                self.block(then);
                if let Some(e) = else_ {
                    self.expr(e);
                }
            }
            ExprKind::Match { scrutinee, arms } => {
                self.expr(scrutinee);
                for a in arms {
                    self.scopes.push(BTreeSet::new());
                    self.pattern(&a.pat);
                    if let Some(e) = &a.guard {
                        self.expr(e);
                    }
                    self.expr(&a.body);
                    self.scopes.pop();
                }
            }
            ExprKind::For {
                pat, iter, body, ..
            } => {
                self.expr(iter);
                self.scopes.push(BTreeSet::new());
                self.pattern(pat);
                self.block(body);
                self.scopes.pop();
            }
            ExprKind::While { cond, body, .. } => {
                self.expr(cond);
                self.block(body);
            }
            ExprKind::Closure { params, body } => {
                self.scopes.push(BTreeSet::new());
                for p in params {
                    self.bind(&p.name.name);
                }
                self.expr(body);
                self.scopes.pop();
            }
            ExprKind::Return(Some(e)) | ExprKind::Break { value: Some(e), .. } => self.expr(e),
            ExprKind::Lit(_)
            | ExprKind::Return(None)
            | ExprKind::Break { value: None, .. }
            | ExprKind::Continue { .. } => (),
        }
    }
}

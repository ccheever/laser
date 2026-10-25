use laser_syntax::ast::*;

pub(super) trait Walk {
    fn expr(&mut self, _: &Expr) {}
    fn stmt(&mut self, _: &Stmt) {}
}

pub(super) fn block(w: &mut impl Walk, b: &Block) {
    for s in &b.stmts {
        w.stmt(s);
        match &s.kind {
            StmtKind::Let { init, .. } | StmtKind::Using { init, .. } => expr(w, init),
            StmtKind::Assign { target, value, .. } => {
                expr(w, target);
                expr(w, value);
            }
            StmtKind::Assert { cond, message } => {
                expr(w, cond);
                if let Some(message) = message {
                    if !matches!(message.kind, ExprKind::Lit(Lit::Str(_))) {
                        expr(w, message);
                    }
                }
            }
            StmtKind::Expr(e) => expr(w, e),
            StmtKind::Provide { bindings, body } => {
                for b in bindings {
                    expr(w, &b.value);
                }
                block(w, body);
            }
            StmtKind::Region { body, .. } => block(w, body),
        }
    }
}

pub(super) fn expr(w: &mut impl Walk, e: &Expr) {
    w.expr(e);
    match &e.kind {
        ExprKind::Field { base, .. } => expr(w, base),
        ExprKind::Index { base, index } => {
            expr(w, base);
            expr(w, index);
        }
        ExprKind::Call { callee, args } => {
            expr(w, callee);
            for a in args {
                expr(w, a);
            }
        }
        ExprKind::MethodCall { receiver, args, .. } => {
            expr(w, receiver);
            for a in args {
                expr(w, a);
            }
        }
        ExprKind::Record { fields, .. } => {
            for f in fields {
                if let Some(v) = &f.value {
                    expr(w, v);
                } else {
                    // @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — shorthand is a real reserved-root read
                    expr(w, &super::print::expr::shorthand(f));
                }
            }
        }
        ExprKind::RecordUpdate { base, fields } => {
            expr(w, base);
            for f in fields {
                if let Some(v) = &f.value {
                    expr(w, v);
                } else {
                    // @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — shorthand is a real reserved-root read
                    expr(w, &super::print::expr::shorthand(f));
                }
            }
        }
        ExprKind::Tuple(es) | ExprKind::List(es) => {
            for e in es {
                expr(w, e);
            }
        }
        ExprKind::Unary { expr: e, .. }
        | ExprKind::Cast { expr: e, .. }
        | ExprKind::Try(e)
        | ExprKind::Await(e) => expr(w, e),
        ExprKind::Binary { lhs, rhs, .. }
        | ExprKind::Range {
            lo: lhs, hi: rhs, ..
        } => {
            expr(w, lhs);
            expr(w, rhs);
        }
        ExprKind::Block(b)
        | ExprKind::Async(b)
        | ExprKind::Unsafe(b)
        | ExprKind::Loop { body: b, .. } => block(w, b),
        ExprKind::If { cond, then, else_ } => {
            expr(w, cond);
            block(w, then);
            if let Some(e) = else_ {
                expr(w, e);
            }
        }
        ExprKind::Match { scrutinee, arms } => {
            expr(w, scrutinee);
            for a in arms {
                if let Some(g) = &a.guard {
                    expr(w, g);
                }
                expr(w, &a.body);
            }
        }
        ExprKind::While {
            cond, spec, body, ..
        }
        | ExprKind::For {
            iter: cond,
            spec,
            body,
            ..
        } => {
            expr(w, cond);
            for e in &spec.invariants {
                expr(w, e);
            }
            if let Some(e) = &spec.decreases {
                expr(w, e);
            }
            block(w, body);
        }
        ExprKind::Closure { body, .. } => expr(w, body),
        ExprKind::Return(v) | ExprKind::Break { value: v, .. } => {
            if let Some(e) = v {
                expr(w, e);
            }
        }
        ExprKind::Template(parts) => {
            for p in parts {
                if let TemplatePart::Expr(e) = p {
                    expr(w, e);
                }
            }
        }
        ExprKind::Lit(_) | ExprKind::Path(_) | ExprKind::Continue { .. } => (),
    }
}

//! The syntax walker the lowering's borrow, mention and reachability decisions
//! share: every subexpression, conservatively, including clause expressions and
//! record-field shorthand; ghost lets are erased (LLP 0007 P60, P61).
use laser_syntax::ast::{self, ExprKind as E, StmtKind};

pub(super) fn walk_arm(arm: &ast::Arm, f: &mut dyn FnMut(&ast::Expr)) {
    if let Some(g) = &arm.guard {
        walk(g, f);
    }
    walk(&arm.body, f);
}

pub(super) fn walk_block(block: &ast::Block, f: &mut dyn FnMut(&ast::Expr)) {
    for stmt in &block.stmts {
        match &stmt.kind {
            StmtKind::Let { ghost: true, .. } => {}
            StmtKind::Let { init, .. } => walk(init, f),
            StmtKind::Assign { target, value, .. } => {
                walk(target, f);
                walk(value, f);
            }
            StmtKind::Assert { cond, message } => {
                walk(cond, f);
                if let Some(m) = message {
                    walk(m, f);
                }
            }
            StmtKind::Expr(e) => walk(e, f),
            StmtKind::Using { init, .. } => walk(init, f),
            StmtKind::Provide { bindings, body } => {
                bindings.iter().for_each(|b| walk(&b.value, f));
                walk_block(body, f);
            }
            StmtKind::Region { body, .. } => walk_block(body, f),
        }
    }
}

/// Every subexpression; conservative for the borrow decisions it serves.
pub(super) fn walk(e: &ast::Expr, f: &mut dyn FnMut(&ast::Expr)) {
    f(e);
    match &e.kind {
        E::Field { base, .. } => walk(base, f),
        E::Index { base, index } => {
            walk(base, f);
            walk(index, f);
        }
        E::Call { callee, args } => {
            walk(callee, f);
            args.iter().for_each(|a| walk(a, f));
        }
        E::MethodCall { receiver, args, .. } => {
            walk(receiver, f);
            args.iter().for_each(|a| walk(a, f));
        }
        E::Record { fields, .. } | E::RecordUpdate { fields, .. } => {
            if let E::RecordUpdate { base, .. } = &e.kind {
                walk(base, f);
            }
            // Sema consumes shorthand fields through this synthesized path,
            // including moves that invalidate an earlier borrow or handle root.
            fields.iter().for_each(|x| match &x.value {
                Some(v) => walk(v, f),
                None => f(&super::calls::shorthand(x)),
            });
        }
        E::Tuple(xs) | E::List(xs) => xs.iter().for_each(|x| walk(x, f)),
        E::Template(parts) => parts.iter().for_each(|p| {
            if let ast::TemplatePart::Expr(x) = p {
                walk(x, f)
            }
        }),
        E::Unary { expr, .. } | E::Try(expr) | E::Cast { expr, .. } | E::Await(expr) => {
            walk(expr, f)
        }
        E::Binary { lhs, rhs, .. }
        | E::Range {
            lo: lhs, hi: rhs, ..
        } => {
            walk(lhs, f);
            walk(rhs, f);
        }
        E::Block(b) | E::Async(b) | E::Unsafe(b) | E::Loop { body: b, .. } => walk_block(b, f),
        E::If { cond, then, else_ } => {
            walk(cond, f);
            walk_block(then, f);
            if let Some(x) = else_ {
                walk(x, f);
            }
        }
        E::Match { scrutinee, arms } => {
            walk(scrutinee, f);
            arms.iter().for_each(|a| walk_arm(a, f));
        }
        E::For {
            iter, spec, body, ..
        } => {
            walk(iter, f);
            for e in spec.invariants.iter().chain(spec.decreases.as_deref()) {
                walk(e, f);
            }
            walk_block(body, f);
        }
        E::While {
            cond, spec, body, ..
        } => {
            walk(cond, f);
            for e in spec.invariants.iter().chain(spec.decreases.as_deref()) {
                walk(e, f);
            }
            walk_block(body, f);
        }
        E::Closure { body, .. } => walk(body, f),
        E::Return(Some(x)) | E::Break { value: Some(x), .. } => walk(x, f),
        _ => {}
    }
}

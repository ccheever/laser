//! A deliberately small sufficient test for unconditional entry paths.
//! @ref LLP 0007#specification-follow-up--2026-10-24 — P63 accepts potentially terminating guarded body recursion
use super::Checker;
use laser_syntax::ast::*;

impl Checker<'_> {
    pub fn specification_entry_block(&mut self, block: &Block) -> bool {
        for stmt in &block.stmts {
            let continues = match &stmt.kind {
                StmtKind::Expr(e)
                | StmtKind::Let { init: e, .. }
                | StmtKind::Using { init: e, .. } => self.specification_entry_expr(e),
                StmtKind::Assign { target, value, .. } => {
                    self.specification_entry_expr(target) && self.specification_entry_expr(value)
                }
                StmtKind::Assert { cond, .. } => self.specification_entry_expr(cond),
                StmtKind::Region { body, .. } => self.specification_entry_block(body),
                StmtKind::Provide { bindings, body } => {
                    bindings
                        .iter()
                        .all(|b| self.specification_entry_expr(&b.value))
                        && self.specification_entry_block(body)
                }
            };
            if !continues {
                return false;
            }
        }
        true
    }
    pub fn specification_entry_expr(&mut self, expr: &Expr) -> bool {
        let continues = match &expr.kind {
            ExprKind::Lit(_)
            | ExprKind::Path(_)
            | ExprKind::Closure { .. }
            | ExprKind::Async(_) => true,
            ExprKind::Call { callee, args } => {
                self.specification_entry_expr(callee)
                    && args.iter().all(|a| self.specification_entry_expr(a))
            }
            ExprKind::MethodCall { receiver, args, .. } => {
                self.specification_entry_expr(receiver)
                    && args.iter().all(|a| self.specification_entry_expr(a))
            }
            ExprKind::Field { base, .. }
            | ExprKind::Unary { expr: base, .. }
            | ExprKind::Cast { expr: base, .. }
            | ExprKind::Await(base) => self.specification_entry_expr(base),
            ExprKind::Index { base, index } => {
                self.specification_entry_expr(base) && self.specification_entry_expr(index)
            }
            ExprKind::Tuple(xs) | ExprKind::List(xs) => {
                xs.iter().all(|e| self.specification_entry_expr(e))
            }
            ExprKind::Template(parts) => parts.iter().all(|p| match p {
                TemplatePart::Expr(e) => self.specification_entry_expr(e),
                _ => true,
            }),
            ExprKind::Record { fields, .. } => fields.iter().all(|f| {
                f.value
                    .as_ref()
                    .is_none_or(|e| self.specification_entry_expr(e))
            }),
            ExprKind::RecordUpdate { base, fields } => {
                self.specification_entry_expr(base)
                    && fields.iter().all(|f| {
                        f.value
                            .as_ref()
                            .is_none_or(|e| self.specification_entry_expr(e))
                    })
            }
            ExprKind::Range { lo, hi, .. } => {
                self.specification_entry_expr(lo) && self.specification_entry_expr(hi)
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let left = self.specification_entry_expr(lhs);
                // The RHS of Boolean operators may be skipped. Do not infer facts after it.
                left && !matches!(op, BinOp::And | BinOp::Or) && self.specification_entry_expr(rhs)
            }
            ExprKind::Block(b) | ExprKind::Unsafe(b) => self.specification_entry_block(b),
            ExprKind::If { cond, .. } => {
                self.specification_entry_expr(cond);
                false
            }
            ExprKind::Match { scrutinee, .. } => {
                self.specification_entry_expr(scrutinee);
                false
            }
            ExprKind::While {
                cond, spec, body, ..
            } => {
                for invariant in &spec.invariants {
                    self.specification_entry_expr(invariant);
                }
                self.specification_entry_expr(cond);
                if matches!(cond.kind, ExprKind::Lit(Lit::Bool(true))) {
                    if let Some(measure) = &spec.decreases {
                        self.specification_entry_expr(measure);
                    }
                    self.specification_entry_block(body);
                }
                false
            }
            ExprKind::For { iter, .. } => {
                self.specification_entry_expr(iter);
                false
            }
            ExprKind::Loop { body, .. } => {
                self.specification_entry_block(body);
                false
            }
            ExprKind::Return(value) | ExprKind::Break { value, .. } => {
                if let Some(value) = value {
                    self.specification_entry_expr(value);
                }
                false
            }
            ExprKind::Try(e) => {
                self.specification_entry_expr(e);
                false
            }
            ExprKind::Continue { .. } => false,
        };
        if continues {
            self.specification_entry_nodes.insert(expr.id);
        }
        continues
    }
}

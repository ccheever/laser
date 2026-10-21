//! Small expression-local range proofs keep `as` infallible without general dataflow.
//! @ref LLP 0001.002#6-numeric-semantics — retain checks when the bounded analysis cannot prove safety
use super::Checker;
use crate::types::Ty;
use laser_core::NodeId;
use laser_syntax::ast::*;

type Bounds = (i128, i128);

impl Checker<'_> {
    pub fn integer_range(&self, node: NodeId) -> Option<Bounds> {
        self.integer_ranges.get(&node).copied()
    }
    pub fn bind_integer_range(&mut self, d: crate::tables::DefId, init: NodeId) {
        // Only immutable bindings retain refinements: loops and inout can change mutable places.
        if !self.tables.def(d).mutable && self.tables.def(d).param_mode != Some(ParamMode::Inout) {
            if let Some(range) = self.integer_range(init) {
                self.integer_bindings.insert(d, range);
            }
        }
    }
    pub fn record_integer_range(&mut self, e: &Expr, ty: &Ty) {
        let Ty::Int(kind) = ty else {
            return;
        };
        let range = match &e.kind {
            ExprKind::Lit(Lit::Int(n)) => i128::try_from(*n).ok().map(|n| (n, n)),
            ExprKind::Path(_) => self
                .place_def(e)
                .and_then(|d| self.integer_bindings.get(&d).copied()),
            ExprKind::Unary {
                op: UnOp::Neg,
                expr,
            } => {
                if let ExprKind::Lit(Lit::Int(n)) = expr.kind {
                    i128::try_from(n)
                        .ok()
                        .and_then(|n| n.checked_neg())
                        .map(|n| (n, n))
                } else {
                    self.integer_range(expr.id)
                        .and_then(|(lo, hi)| Some((hi.checked_neg()?, lo.checked_neg()?)))
                }
            }
            ExprKind::Binary { op, lhs, rhs } => {
                match (self.integer_range(lhs.id), self.integer_range(rhs.id)) {
                    (Some(a), Some(b)) => bit_bounds(*op, a, b),
                    _ => None,
                }
            }
            ExprKind::If {
                then,
                else_: Some(other),
                ..
            } => union(self.integer_range(then.id), self.integer_range(other.id)),
            ExprKind::Block(b) => self.integer_range(b.id),
            ExprKind::Cast { expr, .. } => self.integer_range(expr.id),
            _ => None,
        }
        .unwrap_or_else(|| kind.range());
        self.integer_ranges.insert(e.id, range);
    }
    pub fn record_block_integer_range(&mut self, b: &Block, ty: &Ty) {
        if !matches!(ty, Ty::Int(_)) {
            return;
        }
        let node = b.stmts.last().and_then(|s| match &s.kind {
            StmtKind::Expr(e) => Some(e.id),
            StmtKind::Provide { body, .. } | StmtKind::Region { body, .. } => Some(body.id),
            _ => None,
        });
        if let Some(range) = node.and_then(|n| self.integer_range(n)) {
            self.integer_ranges.insert(b.id, range);
        }
    }
}
fn union(a: Option<Bounds>, b: Option<Bounds>) -> Option<Bounds> {
    let (a, b) = (a?, b?);
    Some((a.0.min(b.0), a.1.max(b.1)))
}
fn bit_bounds(op: BinOp, a: Bounds, b: Bounds) -> Option<Bounds> {
    match op {
        BinOp::BitAnd if a.0 >= 0 || b.0 >= 0 => {
            let max = if a.0 >= 0 && b.0 >= 0 {
                a.1.min(b.1)
            } else if a.0 >= 0 {
                a.1
            } else {
                b.1
            };
            Some((0, max))
        }
        BinOp::BitOr | BinOp::BitXor if a.0 >= 0 && b.0 >= 0 => {
            let bits = 128 - a.1.max(b.1).leading_zeros();
            Some((0, 1i128.checked_shl(bits)?.checked_sub(1)?))
        }
        _ => None,
    }
}

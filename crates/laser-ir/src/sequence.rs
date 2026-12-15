//! @ref LLP 0041#operand-order — a PureExpr can still observe a later
//! edit or trap. Bind it before the next operand's statements if needed.
use laser_syntax::{BinOp, UnaryOp};

use crate::elaborate::FnElab;
use crate::{IrStmt, OwnershipKind, PureExpr, ScalarTy, Ty};

fn must_sequence(value: &PureExpr, effects: &[IrStmt]) -> bool {
    use PureExpr::*;
    match value {
        Local(id, ..) | ContainerLen { container: id, .. } | SliceLen { slice: id, .. } => {
            let mut touched = false;
            crate::loop_writes::visit_operand_writes(effects, &mut |dst| touched |= dst == *id);
            touched
        }
        FieldGet { base, .. } => must_sequence(base, effects),
        Cast { expr, .. } => must_sequence(expr, effects),
        Unary { op, ty, expr, .. } => {
            (*op == UnaryOp::Neg && matches!(ty, Ty::Scalar(ScalarTy::I32 | ScalarTy::I64)))
                || must_sequence(expr, effects)
        }
        Binary {
            op, lhs, rhs, ty, ..
        } => {
            (ty.is_int()
                && matches!(
                    op,
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem
                ))
                || must_sequence(lhs, effects)
                || must_sequence(rhs, effects)
        }
        RecordLit { fields, .. } | SumLit { fields, .. } => {
            fields.iter().any(|e| must_sequence(e, effects))
        }
        _ => false,
    }
}

impl FnElab<'_, '_> {
    // Preserve the original places for loans and moves. A later argument
    // may contain several effects. Insert evaluations in source order at
    // the boundary before the first of those effects.
    pub(crate) fn sequence_before<'e>(
        &mut self,
        earlier: impl IntoIterator<Item = &'e mut PureExpr>,
        mut boundary: usize,
        out: &mut Vec<IrStmt>,
    ) {
        if boundary == out.len() || !self.elab.k_imports {
            return;
        }
        for expr in earlier {
            let ty = expr.ty();
            if !matches!(
                ty,
                Ty::Scalar(_)
                    | Ty::Handle(_)
                    | Ty::Record(_)
                    | Ty::Sum(_)
                    | Ty::FixedArray { .. }
                    | Ty::V128U8
            ) || self.elab.type_defs().ownership(ty) != OwnershipKind::Copy
                || !must_sequence(expr, &out[boundary..])
            {
                continue;
            }
            let span = expr.span();
            let dst = self.fresh_tmp(ty, span);
            let value = std::mem::replace(expr, PureExpr::Local(dst, ty, span));
            out.insert(boundary, IrStmt::Let { dst, value, span });
            boundary += 1;
        }
    }
}

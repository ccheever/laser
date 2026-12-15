//! @ref LLP 0043.019#edited-arguments — native siblings only.
//! @ref LLP 0043.020#formal-arguments-and-fields — a provider's
//! locals and record numbers are two distinct namespaces.
use crate::*;
use laser_syntax::{BinOp, ParamMode, UnaryOp};
use std::collections::BTreeMap;

type Slots = BTreeMap<RecordId, ExportedRecord>;

pub(super) fn admit(
    f: &mut ExportedFn,
    def: &IrFunction,
    slots: &Slots,
    numeric: &impl Fn(RecordId) -> bool,
) -> bool {
    let value = |ty| match ty {
        Ty::Record(r) => slots.contains_key(&r),
        Ty::Scalar(_) => true,
        _ => false,
    };
    def.export_abi
        && f.facets.fail_sum.is_none()
        && f.ensures.is_empty()
        && value(f.ret_ty)
        && f.params.iter().all(|(_, mode, ty, project)| {
            !project
                && matches!(mode, ParamMode::In | ParamMode::InOut)
                && match ty {
                    Ty::Slice { writable, .. } => *writable == (*mode == ParamMode::InOut),
                    // @ref LLP 0043.025.003#across-a-call — a public
                    // record with a bool field is not an ordinary numeric row.
                    Ty::SlabView(r) | Ty::RowEdit(r) => {
                        matches!(ty, Ty::RowEdit(_)) == (*mode == ParamMode::InOut)
                            && slots.contains_key(r)
                            && numeric(*r)
                    }
                    Ty::ArenaScalar(_) => true,
                    Ty::Arena(r) => slots.contains_key(r),
                    _ => value(*ty),
                }
        })
        && f.requires.iter_mut().all(|e| {
            normalize(e, &def.params, &f.params, slots) == Some(Ty::Scalar(ScalarTy::Bool))
        })
}

const BOOL: Ty = Ty::Scalar(ScalarTy::Bool);
const U32: Ty = Ty::Scalar(ScalarTy::U32);

// Field names and offsets are compared by shared_records::consistent.
// Validate every edge in the expression against that same graph. Rewrite
// formal references on the exported copy only, preserving clause order.
fn normalize(
    expr: &mut PureExpr,
    ids: &[LocalId],
    params: &[(String, ParamMode, Ty, bool)],
    slots: &Slots,
) -> Option<Ty> {
    let formal = |id: &mut LocalId| {
        let index = ids.iter().position(|l| l == id)?;
        *id = LocalId(index as u32);
        Some(params.get(index)?.2)
    };
    let child = |e: &mut PureExpr| normalize(e, ids, params, slots);
    let ty = expr.ty();
    match expr {
        PureExpr::Bool(..) => {}
        PureExpr::Int(n, U32, _) if u32::try_from(*n).is_ok() => {}
        PureExpr::Local(id, ..) => {
            if formal(id)? != ty {
                return None;
            }
        }
        PureExpr::SliceLen { slice, .. } => {
            if !matches!(formal(slice)?, Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_)) {
                return None;
            }
        }
        PureExpr::ContainerLen { container, .. } => {
            if !matches!(formal(container)?, Ty::Arena(_) | Ty::ArenaScalar(_)) {
                return None;
            }
        }
        PureExpr::FieldGet {
            base,
            record,
            field_idx,
            ..
        } => {
            if child(base)? != Ty::Record(*record)
                || slots.get(record)?.fields.get(*field_idx as usize)?.1 != ty
            {
                return None;
            }
        }
        PureExpr::Unary {
            op: UnaryOp::Not,
            expr,
            ..
        } => {
            if child(expr)? != BOOL || ty != BOOL {
                return None;
            }
        }
        PureExpr::Binary { op, lhs, rhs, .. } => {
            use BinOp::*;
            let input = child(lhs)?;
            if child(rhs)? != input {
                return None;
            }
            match op {
                Add | Sub | Mul if input == U32 && ty == U32 => {}
                And | Or if input == BOOL && ty == BOOL => {}
                Eq | Ne if matches!(input, BOOL | U32) && ty == BOOL => {}
                Lt | Le | Gt | Ge if input == U32 && ty == BOOL => {}
                _ => return None,
            }
        }
        _ => return None,
    }
    Some(ty)
}

// The declaration graph has been reserved in the caller before
// importing functions. Only field paths can mention nominal types.
pub(crate) fn translate(e: &mut PureExpr, remap: &mut impl FnMut(Ty) -> Ty) {
    match e {
        PureExpr::Local(_, ty, _) => *ty = remap(*ty),
        PureExpr::FieldGet {
            base, record, ty, ..
        } => {
            translate(base, remap);
            if let Ty::Record(id) = remap(Ty::Record(*record)) {
                *record = id;
            }
            *ty = remap(*ty);
        }
        PureExpr::Unary { expr, .. } => translate(expr, remap),
        PureExpr::Binary { lhs, rhs, .. } => {
            translate(lhs, remap);
            translate(rhs, remap);
        }
        _ => {}
    }
}

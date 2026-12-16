//! @ref LLP 0040.002.000#trial-contract — validate ordinary K rows
//! bottom up. A repeated child needs one verdict, not one per path.
use laser_syntax::ParamMode;

use crate::aggregates::Aggregate;
use crate::ir::IrModule;
use crate::types::*;

#[derive(Clone, Copy)]
enum Shape {
    Valid,
    Field(usize),
    Invalid(&'static str),
}

fn shapes(m: &IrModule) -> Vec<Shape> {
    // The layout solver diagnoses cycles and omits those nodes.
    let mut result = vec![Shape::Invalid("no finite layout"); m.records.len()];
    for node in &m.aggregate_order {
        let Aggregate::Record(id) = *node else {
            continue;
        };
        let row = m.record(id);
        result[id.0 as usize] = if row.layout_kind == LayoutKind::SlabIbslV1 {
            Shape::Invalid("a nested field cannot use slab layout")
        } else if row.fields.is_empty() {
            Shape::Invalid("an ordinary row needs at least one field")
        } else if let Some(index) = row.fields.iter().position(|f| match f.ty {
            Ty::Scalar(
                ScalarTy::U8
                | ScalarTy::U32
                | ScalarTy::I32
                | ScalarTy::U64
                | ScalarTy::I64
                | ScalarTy::F32
                | ScalarTy::F64,
            ) => false,
            Ty::Record(child) => !matches!(result[child.0 as usize], Shape::Valid),
            _ => true,
        }) {
            Shape::Field(index)
        } else if row.ownership != OwnershipKind::Copy {
            Shape::Invalid("a row load requires Copy ownership")
        } else if row.size == 0 || row.size > i32::MAX as u32 {
            Shape::Invalid("row stride must fit the portable signed 32-bit byte range")
        } else {
            Shape::Valid
        };
    }
    result
}

// @ref LLP 0043.025.002#local-storage-and-validation — the native
// interface also needs the numeric verdict, but most modules have no rows.
pub(super) fn eligible(m: &IrModule) -> impl Fn(RecordId) -> bool + '_ {
    let checked = std::cell::OnceCell::new();
    move |id| {
        matches!(
            checked.get_or_init(|| shapes(m)).get(id.0 as usize),
            Some(Shape::Valid)
        )
    }
}

fn invalid_path(m: &IrModule, shapes: &[Shape], mut id: RecordId) -> Option<String> {
    if matches!(shapes[id.0 as usize], Shape::Valid) {
        return None;
    }
    let mut path = m.record(id).name.clone();
    loop {
        match shapes[id.0 as usize] {
            Shape::Valid => return None,
            Shape::Invalid(reason) => return Some(format!("{path}: {reason}")),
            Shape::Field(i) => {
                let field = &m.record(id).fields[i];
                path.push('.');
                path.push_str(&field.name);
                if let Ty::Record(child) = field.ty {
                    id = child;
                } else {
                    return Some(format!(
                        "{path} needs a fixed-width numeric type or ordinary numeric record"
                    ));
                }
            }
        }
    }
}

// @ref LLP 0043.025.010#construction — stride cannot bound the depth
// or number of records Pilot constructs. Count every child occurrence,
// sharing only the calculation. Missing and cyclic nodes stay over budget.
fn construction(m: &IrModule) -> Vec<(u32, u32)> {
    let mut costs = vec![(u32::MAX, u32::MAX); m.records.len()];
    for node in &m.aggregate_order {
        let Aggregate::Record(id) = *node else {
            continue;
        };
        let (mut depth, mut nodes) = (1u32, 1u32);
        for field in &m.record(id).fields {
            let (child_depth, child_nodes) = match field.ty {
                Ty::Record(child) => costs[child.0 as usize],
                _ => (0, 1),
            };
            depth = depth.max(child_depth.saturating_add(1));
            nodes = nodes.saturating_add(child_nodes);
        }
        costs[id.0 as usize] = (depth, nodes);
    }
    costs
}

pub(super) fn check(m: &IrModule, diags: &mut Vec<Diagnostic>) {
    let mut checked = None;
    let mut costs = None;
    for f in &m.functions {
        // @ref LLP 0040.002.001#revised-trial — charge the padded storage
        // across all declarations, before either backend constructs values.
        let mut remaining = 4096u64;
        let mut available = 8192u64;
        for l in &f.locals {
            let Ty::FixedRows { row, len } = l.ty else {
                continue;
            };
            let r = m.record(row);
            let size = u64::from(r.size) * u64::from(len);
            let (depth, nodes) = costs.get_or_insert_with(|| construction(m))[row.0 as usize];
            let count = u64::from(nodes) * u64::from(len);
            let reason = if let Some(reason) =
                invalid_path(m, checked.get_or_insert_with(|| shapes(m)), row)
            {
                Some(reason)
            } else if size > remaining {
                Some(format!(
                    "local record arrays exceed 4096 bytes in this function ({size} requested, {remaining} left)"
                ))
            } else if depth > 8 {
                Some("local record arrays allow at most 8 levels of records".to_owned())
            } else if count > available {
                Some(format!(
                    "local record arrays exceed 8192 values in this function ({count} requested, {available} left)"
                ))
            } else {
                remaining -= size;
                available -= count;
                None
            };
            if let Some(message) = reason {
                diags.push(Diagnostic {
                    code: "LSR1003",
                    severity: Severity::Error,
                    span: l.span,
                    message,
                    hint: None,
                });
            }
        }
        for &pid in &f.params {
            let l = &f.locals[pid.0 as usize];
            let (Ty::SlabView(id) | Ty::RowEdit(id)) = l.ty else {
                continue;
            };
            let row = m.record(id);
            let edit = matches!(l.ty, Ty::RowEdit(_));
            let slab = row.layout_kind == LayoutKind::SlabIbslV1;
            let reason = if edit && (l.mode != ParamMode::InOut || slab) {
                Some("an editable slice requires initialized ordinary records".into())
            } else if !edit && l.mode != ParamMode::In {
                Some(format!("parameter `{}` must be read-only", l.name))
            } else if m.closed_calls && !slab {
                invalid_path(m, checked.get_or_insert_with(|| shapes(m)), id)
            } else if row.ownership != OwnershipKind::Copy {
                Some("a row load requires Copy ownership".into())
            } else if slab {
                None
            } else if row.fields.is_empty() {
                Some("an ordinary row must have at least one field".into())
            } else {
                // @ref LLP 0038.003#row-contract — Beam retains its flat row ABI.
                row.fields
                    .iter()
                    .find(|field| {
                        !matches!(
                            field.ty,
                            Ty::Scalar(
                                ScalarTy::U8
                                    | ScalarTy::U32
                                    | ScalarTy::I32
                                    | ScalarTy::U64
                                    | ScalarTy::I64
                                    | ScalarTy::F32
                                    | ScalarTy::F64
                            )
                        )
                    })
                    .map(|field| format!("field `{}` needs a fixed-width numeric type", field.name))
            };
            if let Some(reason) = reason {
                let source = m
                    .source
                    .get(l.span.start as usize..l.span.end as usize)
                    .unwrap_or("");
                let view = if edit {
                    "edit Slice"
                } else if m.closed_calls && !source.contains("SlabView") && !slab {
                    "Slice"
                } else {
                    "SlabView"
                };
                diags.push(Diagnostic {
                    code: "LSR1003",
                    severity: Severity::Error,
                    span: l.span,
                    message: format!("{view}[{}]: {reason}", row.name),
                    hint: Some(
                        "Use an initialized nonempty ordinary record of fixed-width numbers."
                            .into(),
                    ),
                });
            }
        }
    }
}

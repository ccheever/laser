//! @ref LLP 0046.047.004#revision — expose a private parameter's
//! checked fields to ordinary scalar substitution. Never rewrite the
//! executable IR, its nominal types, or the native argument list.
use crate::domain_ops::{MAX_PACK, VarMap};
use crate::farkas::LinIneq;
use crate::lean_mask::scalar_tag_lean;
use crate::witness::{CalleeMeta, FnWitnessBuilder};
use laser_ir::*;
use laser_syntax::ParamMode;
use std::collections::BTreeSet;

impl VarMap {
    pub(crate) fn pack_record_args(&mut self, f: &IrFunction, records: &[RecordDef]) {
        if f.is_pub
            || f.export_abi
            || f.facets.raw
            || f.requires.is_empty()
            || !f
                .params
                .iter()
                .any(|p| matches!(f.locals[p.0 as usize].ty, Ty::Record(_)))
        {
            return;
        }
        let mut needed: BTreeSet<_> = f.requires.iter().flat_map(PureExpr::read_locals).collect();
        visit_operand_writes(&f.body, &mut |id| {
            needed.remove(&id);
        });
        for &p in &f.params {
            let param = &f.locals[p.0 as usize];
            let Ty::Record(record) = param.ty else {
                continue;
            };
            if !needed.contains(&p)
                || !param.is_param
                || param.id != p
                || param.is_mut
                || param.is_project
                || param.mode != ParamMode::In
            {
                continue;
            }
            let Some(def) = RecordDef::resolved(records, record) else {
                continue;
            };
            if def.ownership != OwnershipKind::Copy
                || def.fields.is_empty()
                || def.fields.len() > MAX_PACK - self.n()
            {
                continue;
            }
            let fields: Option<Vec<_>> = def
                .fields
                .iter()
                .map(|field| match field.ty {
                    Ty::Scalar(sc) if sc.is_int() => Some(sc),
                    _ => None,
                })
                .collect();
            let Some(fields) = fields else { continue };
            self.records.insert(
                p,
                RecordProjection {
                    record,
                    first: self.n(),
                    fields,
                },
            );
            for field in &def.fields {
                self.names.push(format!("{}.{}", param.name, field.name));
            }
        }
    }

    pub(crate) fn field_slot(&self, e: &PureExpr) -> Option<usize> {
        let PureExpr::FieldGet {
            base,
            record,
            field_idx,
            ty,
            ..
        } = e
        else {
            return None;
        };
        if let PureExpr::ResultVal(Ty::Record(actual), _) = **base
            && actual == *record
            && self.record_result == Some(actual)
            && *field_idx == 0
            && *ty == Ty::Scalar(ScalarTy::U32)
        {
            return self.result_var;
        }
        let PureExpr::Local(id, Ty::Record(actual), _) = **base else {
            return None;
        };
        if actual != *record {
            return None;
        }
        self.records.get(&id)?.slot(*record, *field_idx, *ty)
    }
}

impl CalleeMeta {
    pub(crate) fn accepts_args(&self, args: &[(ParamMode, PureExpr)]) -> bool {
        self.params.len() == args.len()
            && self.params.iter().zip(args).all(|(id, (mode, arg))| {
                self.projections
                    .get(id)
                    .is_none_or(|plan| *mode == ParamMode::In && plan.accepts(arg))
            })
    }
}

impl FnWitnessBuilder<'_> {
    pub(crate) fn call_operands(
        &mut self,
        callee: FnId,
        args: &[(ParamMode, PureExpr)],
        sid: u32,
        known: bool,
        hyps: &[LinIneq],
    ) -> Vec<String> {
        let mut out = Vec::with_capacity(args.len());
        for (idx, (_, a)) in args.iter().enumerate() {
            let projected = self
                .callee_meta
                .get(&callee)
                .filter(|_| known)
                .and_then(|m| m.projections.get(&m.params[idx]));
            if let Some(plan) = projected {
                self.projected_calls.insert(sid);
                match a {
                    PureExpr::RecordLit { fields, .. } => {
                        for expr in fields {
                            out.push(self.ser_cexpr(expr, hyps));
                        }
                    }
                    PureExpr::Local(id, _, _) => {
                        for (i, &ty) in plan.fields.iter().enumerate() {
                            let tag = scalar_tag_lean(ty);
                            let var = self
                                .vmap
                                .records
                                .get(id)
                                .and_then(|p| p.slot(plan.record, i as u32, Ty::Scalar(ty)));
                            out.push(match var {
                                Some(v) => format!("(var {v} {tag})"),
                                None => format!("(opaque {tag})"),
                            });
                        }
                    }
                    PureExpr::FieldGet { .. } => {
                        for &ty in &plan.fields {
                            out.push(format!("(opaque {})", scalar_tag_lean(ty)));
                        }
                    }
                    _ => unreachable!("checked argument projection"),
                }
            } else if let PureExpr::Local(id, _, _) = a
                && let Some(lv) = self.vmap.len_var.get(id)
            {
                out.push(format!("(var {lv} u32)"));
            } else if let Some(n) = a.constant_slice_len() {
                out.push(format!("(lit {n} u32)"));
            } else {
                out.push(self.ser_cexpr(a, hyps));
            }
        }
        out
    }
}

// Only in a substituted precondition. The caller already evaluates
// *all* literal fields, including every checked sibling in order.
pub(crate) fn select_actual_fields(e: &mut PureExpr) {
    match e {
        PureExpr::FieldGet {
            base,
            record,
            field_idx,
            ty,
            ..
        } => {
            if let PureExpr::RecordLit {
                record: actual,
                fields,
                ..
            } = &**base
                && record == actual
                && let Some(value) = fields.get(*field_idx as usize)
                && *ty == value.ty()
            {
                *e = value.clone();
            }
        }
        PureExpr::Binary { lhs, rhs, .. } => {
            select_actual_fields(lhs);
            select_actual_fields(rhs);
        }
        PureExpr::Unary { expr, .. } => select_actual_fields(expr),
        _ => {}
    }
}

// @ref LLP 0048.000#revision — reuse the scalar result rule only
// for an exact one-field nominal constructor on every return path.
fn singleton(records: &[RecordDef], ty: Ty) -> Option<&RecordDef> {
    let Ty::Record(id) = ty else { return None };
    let def = RecordDef::resolved(records, id)?;
    let [field] = def.fields.as_slice() else {
        return None;
    };
    (def.ownership == OwnershipKind::Copy && field.ty == Ty::Scalar(ScalarTy::U32)).then_some(def)
}

fn constructors(body: &[IrStmt], id: RecordId, exits: &mut usize) -> bool {
    body.iter().all(|stmt| match stmt {
        IrStmt::Return {
            value: Some(PureExpr::RecordLit { record, fields, .. }),
            ..
        } => {
            *exits += 1;
            *record == id && matches!(fields.as_slice(), [e] if e.ty() == Ty::Scalar(ScalarTy::U32))
        }
        IrStmt::If {
            then_body,
            else_body,
            ..
        } => constructors(then_body, id, exits) && constructors(else_body, id, exits),
        IrStmt::Let { .. } => true,
        _ => false,
    })
}

impl VarMap {
    pub(crate) fn pack_record_results(&mut self, f: &IrFunction, records: &[RecordDef]) {
        let mut exits = 0;
        if !f.is_pub
            && !f.export_abi
            && !f.facets.raw
            && !f.ensures.is_empty()
            && f.facets.fail_sum.is_none()
            && self.n() < MAX_PACK
            && let Some(def) = singleton(records, f.ret_ty)
            && constructors(&f.body, def.id, &mut exits)
            && exits > 0
        {
            self.record_result = Some(def.id);
            self.record_exits = exits;
            self.result_var = Some(self.n());
            self.names.push("result".into());
        }
        if self.record_calls.is_empty() {
            return;
        }
        let mut once = BTreeSet::new();
        let mut repeated = BTreeSet::new();
        visit_operand_writes(&f.body, &mut |id| {
            if !once.insert(id) {
                repeated.insert(id);
            }
        });
        for &id in &self.record_calls {
            if self.n() >= MAX_PACK {
                break;
            }
            let local = &f.locals[id.0 as usize];
            if local.is_param
                || local.is_project
                || !local.is_temp
                || local.id != id
                || !once.contains(&id)
                || repeated.contains(&id)
            {
                continue;
            }
            let Some(def) = singleton(records, local.ty) else {
                continue;
            };
            self.records.insert(
                id,
                RecordProjection {
                    record: def.id,
                    first: self.n(),
                    fields: vec![ScalarTy::U32],
                },
            );
            self.names
                .push(format!("{}.{}", local.name, def.fields[0].name));
        }
    }

    // Used only for the assignment and loop havoc of a call
    // destination. Never treat a whole record expression as a number.
    pub(crate) fn call_var(&self, id: LocalId) -> Option<&usize> {
        self.local_var.get(&id).or_else(|| {
            if !self.record_calls.contains(&id) {
                return None;
            }
            Some(&self.records.get(&id)?.first)
        })
    }
}

#[test]
fn only_the_declared_coordinate_denotes_a_number() {
    use crate::domain_ops::expr_as_var;
    let src = "record Row:\n  ordinal:u32\nfn row(i:u32)->Row:\n  ensures result.ordinal==i\n  return Row(ordinal:i)\n";
    let beam = laser_syntax::compact::lower(src).unwrap();
    let m = elaborate_k("row", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let f = &m.functions[0];
    let mut vars = VarMap::build(f);
    vars.pack_record_results(f, &m.records);
    let PureExpr::Binary { lhs, .. } = &f.ensures[0] else {
        panic!()
    };
    let PureExpr::FieldGet { base, .. } = &**lhs else {
        panic!()
    };
    assert!(vars.result_var.is_some());
    assert_eq!(expr_as_var(lhs, &vars), vars.result_var);
    assert_eq!(expr_as_var(base, &vars), None);
    let oct = crate::octagon::ClosedOctagon::top(vars.n());
    assert_eq!(crate::domain_ops::eval_interval(base, &oct, &vars), None);
}

//! @ref LLP 0041.004#conversions — use ordinary preconditions for
//! narrowing so Pilot, native code and the verifier see the same guard.
use crate::elaborate::{FnElab, FnSigInfo};
use crate::loan_ends::Groups;
use crate::*;
use laser_syntax::{BinOp, CallArg, ParamMode, Span};
use std::collections::BTreeMap;

impl FnElab<'_, '_> {
    pub(crate) fn size_conversion(
        &mut self,
        name: &str,
        args: &[CallArg],
        span: Span,
        out: &mut Vec<IrStmt>,
    ) -> PureExpr {
        let hole = PureExpr::Hole {
            expected: Ty::Hole,
            span,
        };
        let Some(width) = self.elab.target else {
            self.elab.err(
                "LSR0105",
                span,
                "size conversions require an explicit target",
                None,
            );
            return hole;
        };
        self.elab.uses_size = true;
        let size = ScalarTy::Usize(width);
        let (from, to) = match name {
            "usize_from_u32" => (ScalarTy::U32, size),
            "usize_from_u64" => (ScalarTy::U64, size),
            "u32_from_usize" => (size, ScalarTy::U32),
            _ => unreachable!(),
        };
        if args.len() != 1 || args[0].mode.is_some_and(|m| m != ParamMode::In) {
            self.elab
                .err("LSR0106", span, "size conversion takes one input", None);
            return hole;
        }
        // Keep the same contract grammar at both widths. A narrowing call
        // cannot be discarded by the expression-only contract lowering.
        if self.in_contract {
            self.elab
                .err("LSR0105", span, "use a size comparison in a contract", None);
            return hole;
        }
        let value = self.lower_expr_to_pure(&args[0].value, Some(Ty::Scalar(from)), out);
        let value = self.check_type(value, Ty::Scalar(from));
        if from.size_align().0 <= to.size_align().0 {
            return cast(value, to, span);
        }
        let helpers = &mut self.elab.conversions;
        let callee = if let Some(f) = helpers.iter().find(|f| f.name == name) {
            f.id
        } else {
            // @ref LLP 0043.025.006#concrete-obligations — a conversion and
            // a specialized call can be discovered in either order.
            let id = FnId(self.elab.fn_sigs.len() as u32);
            self.elab.fn_sigs.push(FnSigInfo {
                params: vec![("value".into(), ParamMode::In, Ty::Scalar(from), false)],
                ret_ty: Ty::Scalar(to),
                facets: FacetSet {
                    no_gc: true,
                    ..Default::default()
                },
                requires_named_args: false,
            });
            helpers.push(narrowing(id, name, from, to, span));
            id
        };
        let dst = self.fresh_tmp(Ty::Scalar(to), span);
        out.push(IrStmt::Call {
            dst: Some(dst),
            callee,
            args: vec![(ParamMode::In, value)],
            is_try: false,
            on_err_drops: Vec::new(),
            requires_unchecked: false,
            site_id: 0,
            span,
        });
        PureExpr::Local(dst, Ty::Scalar(to), span)
    }
}

fn cast(value: PureExpr, to: ScalarTy, span: Span) -> PureExpr {
    PureExpr::Cast {
        expr: Box::new(value),
        to,
        sign_ext_bits: 0,
        span,
    }
}

fn narrowing(id: FnId, name: &str, from: ScalarTy, to: ScalarTy, span: Span) -> IrFunction {
    let ty = Ty::Scalar(from);
    let x = LocalId(0);
    let value = PureExpr::Local(x, ty, span);
    let max = to.bounds().unwrap().1;
    IrFunction {
        id,
        operation: None,
        name: name.into(),
        is_pub: false,
        export_abi: false,
        params: vec![x],
        ret_ty: Ty::Scalar(to),
        facets: FacetSet {
            no_gc: true,
            ..Default::default()
        },
        certify: CertifySet::default(),
        validated: vec![],
        view_method: false,
        requires: vec![PureExpr::Binary {
            op: BinOp::Le,
            lhs: Box::new(value.clone()),
            rhs: Box::new(PureExpr::Int(max, ty, span)),
            ty: Ty::Scalar(ScalarTy::Bool),
            unchecked: false,
            site_id: 0,
            span,
        }],
        ensures: vec![],
        locals: vec![LocalDecl {
            id: x,
            name: "value".into(),
            ty,
            is_mut: false,
            is_param: true,
            is_project: false,
            is_temp: false,
            field_snapshot: false,
            mode: ParamMode::In,
            span,
        }],
        body: vec![IrStmt::Return {
            value: Some(cast(value, to, span)),
            span,
        }],
        header_span: span,
        span,
    }
}

// @ref LLP 0041.004#conversions — the Lean checker accepts contracts
// of earlier callees only. Prepend narrowing helpers to the resolved order.
// Ordinary modules without operation parameters keep declaration order.
pub(crate) fn order_functions(
    functions: &mut Vec<IrFunction>,
    helpers: &mut Vec<IrFunction>,
    loan_groups: &mut BTreeMap<FnId, Groups>,
    expanded: bool,
) {
    if !expanded && helpers.is_empty() {
        return;
    }
    let offset = helpers.len();
    functions.append(helpers);
    functions.rotate_right(offset);
    let mut positions = vec![FnId(0); functions.len()];
    for (index, f) in functions.iter().enumerate() {
        positions[f.id.0 as usize] = FnId(index as u32);
    }
    // @ref LLP 0043.027.000#function-order — source groups and call
    // operands use the same old IDs. Move each once, including cycles.
    for (id, groups) in std::mem::take(loan_groups) {
        loan_groups.insert(positions[id.0 as usize], groups);
    }
    for (index, f) in functions.iter_mut().enumerate() {
        f.id = FnId(index as u32);
        visit_calls(&mut f.body, &mut |id| *id = positions[id.0 as usize]);
    }
}

pub(crate) fn visit_calls(stmts: &mut [IrStmt], relocate: &mut impl FnMut(&mut FnId)) {
    for stmt in stmts {
        match stmt {
            IrStmt::Call { callee, .. }
            | IrStmt::Tailcall {
                callee_id: Some(callee),
                ..
            } => relocate(callee),
            IrStmt::ForCounted { body, .. } | IrStmt::While { body, .. } => {
                visit_calls(body, relocate)
            }
            IrStmt::WithLock {
                init_call, body, ..
            } => {
                if let Some(call) = init_call {
                    visit_calls(std::slice::from_mut(call.as_mut()), relocate)
                }
                visit_calls(body, relocate);
            }
            IrStmt::If {
                then_body,
                else_body,
                ..
            } => {
                visit_calls(then_body, relocate);
                visit_calls(else_body, relocate);
            }
            IrStmt::Match { arms, .. } => {
                for arm in arms {
                    visit_calls(&mut arm.body, relocate)
                }
            }
            IrStmt::SwitchInt { arms, default, .. } => {
                for arm in arms {
                    visit_calls(&mut arm.body, relocate)
                }
                visit_calls(default, relocate);
            }
            _ => {}
        }
    }
}

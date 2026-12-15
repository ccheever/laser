//! @ref LLP 0041.004#conversions — use ordinary preconditions for
//! narrowing so Pilot, native code and the verifier see the same guard.
use crate::elaborate::FnElab;
use crate::*;
use laser_syntax::{BinOp, CallArg, ParamMode, Span};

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
            let id = FnId((self.elab.fn_sigs.len() + helpers.len()) as u32);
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
// of earlier callees only. Keep the original order among user functions
// and move just the generated narrowing helper before its callers.
pub(crate) fn prepend_helpers(functions: &mut Vec<IrFunction>, helpers: &mut Vec<IrFunction>) {
    if helpers.is_empty() {
        return;
    }
    let users = functions.len() as u32;
    let offset = helpers.len() as u32;
    let relocate = |id: &mut FnId| {
        id.0 = if id.0 < users {
            id.0 + offset
        } else {
            id.0 - users
        };
    };
    functions.append(helpers);
    functions.rotate_right(offset as usize);
    for f in functions {
        relocate(&mut f.id);
        relocate_calls(&mut f.body, &relocate);
    }
}

fn relocate_calls(stmts: &mut [IrStmt], relocate: &impl Fn(&mut FnId)) {
    for stmt in stmts {
        match stmt {
            IrStmt::Call { callee, .. }
            | IrStmt::Tailcall {
                callee_id: Some(callee),
                ..
            } => relocate(callee),
            IrStmt::ForCounted { body, .. } | IrStmt::While { body, .. } => {
                relocate_calls(body, relocate)
            }
            IrStmt::WithLock {
                init_call, body, ..
            } => {
                if let Some(call) = init_call {
                    relocate_calls(std::slice::from_mut(call.as_mut()), relocate)
                }
                relocate_calls(body, relocate);
            }
            IrStmt::If {
                then_body,
                else_body,
                ..
            } => {
                relocate_calls(then_body, relocate);
                relocate_calls(else_body, relocate);
            }
            IrStmt::Match { arms, .. } => {
                for arm in arms {
                    relocate_calls(&mut arm.body, relocate)
                }
            }
            IrStmt::SwitchInt { arms, default, .. } => {
                for arm in arms {
                    relocate_calls(&mut arm.body, relocate)
                }
                relocate_calls(default, relocate);
            }
            _ => {}
        }
    }
}

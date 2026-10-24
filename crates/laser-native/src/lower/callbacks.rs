//! Noncapturing scalar function handles use closed-program tags, then the
//! existing match/direct-call IR; both emitters share one dispatch decision.
//! @ref LLP 0007#specification-follow-up--2026-10-24 — P63 pins known callback measures across Pilot, C and Rust
use super::*;

pub(super) fn scalar_callback(ty: &STy, tables: &Tables) -> bool {
    match ty {
        STy::Fn {
            is_async: false,
            params,
            param_modes,
            ret,
            uses,
            ..
        } => {
            let scalar = |ty: &STy| {
                matches!(
                    ty,
                    STy::Unit | STy::Bool | STy::Int(_) | STy::Float(FloatKind::F64)
                ) || matches!(ty, STy::Adt { def, args } if args.is_empty()
                    && tables.variants.get(def).is_some_and(|vs| vs.iter().all(|(_, fields)| fields.is_empty())))
            };
            params.iter().all(scalar)
                && (scalar(ret)
                    || matches!(ret.as_ref(), STy::Adt { def, .. } if tables.def(*def).name == "Ordering"))
                && !param_modes.contains(&ParamMode::Inout)
                && uses.as_ref().is_none_or(|uses| uses.is_empty())
        }
        _ => false,
    }
}

impl Lower<'_> {
    pub(super) fn function_handle(&self, def: DefId, span: Span) -> R<ExprKind> {
        let sig = &self.tables.fn_sigs[&def];
        if sig.is_async
            || sig.self_mode.is_some()
            || !sig.uses.is_empty()
            || !sig.generics.is_empty()
        {
            return refuse(
                span,
                "a native callback with async, receiver, authority or generic parameters",
            );
        }
        self.fns
            .get(&def)
            .map(|index| ExprKind::Int(*index as i128))
            .ok_or_else(|| Unsupported {
                span,
                what: "a builtin used as a native callback".into(),
            })
    }

    pub(super) fn callback_call(
        &mut self,
        b: &mut Body,
        ty: Ty,
        callee: &ast::Expr,
        args: &[ast::Expr],
    ) -> R<Expr> {
        let source = self
            .tables
            .ty(callee.id)
            .cloned()
            .ok_or_else(|| Unsupported {
                span: callee.span,
                what: "an unresolved callback type".into(),
            })?;
        if !scalar_callback(&source, self.tables) {
            return refuse(
                callee.span,
                "a callback outside the synchronous scalar native ABI",
            );
        }
        let STy::Fn {
            params,
            param_modes,
            ret,
            ..
        } = source
        else {
            unreachable!()
        };
        let target = self.expr(b, callee)?;
        let tag = self.temp_local(b, "callback", target.ty.clone());
        let mut stmts = vec![ir::Stmt::Let(Pat::Bind(tag), target)];
        let mut arguments = vec![];
        for arg in args {
            let value = self.expr(b, arg)?;
            let local = self.temp_local(b, "callback_arg", value.ty.clone());
            stmts.push(ir::Stmt::Let(Pat::Bind(local), value));
            arguments.push(local);
        }
        let mut candidates = self
            .fns
            .iter()
            .filter_map(|(def, index)| {
                let sig = self.tables.fn_sigs.get(def)?;
                (!sig.is_async
                    && sig.self_mode.is_none()
                    && sig.uses.is_empty()
                    && sig.generics.is_empty()
                    && sig.ret == *ret
                    && sig.params.len() == params.len()
                    && sig.params.iter().zip(&params).zip(&param_modes).all(
                        |(((_, mode, actual), expected), expected_mode)| {
                            *mode != ParamMode::Inout
                                && actual == expected
                                && (*mode == ParamMode::Own) == (*expected_mode == ParamMode::Own)
                        },
                    ))
                .then_some(*index)
            })
            .collect::<Vec<_>>();
        candidates.sort();
        let mut arms = candidates
            .into_iter()
            .map(|index| ir::Arm {
                pat: Pat::Int(index as i128),
                guard: None,
                body: Expr {
                    ty: ty.clone(),
                    kind: ExprKind::Call(
                        index,
                        arguments
                            .iter()
                            .zip(&param_modes)
                            .map(|(local, mode)| {
                                let local_ty = &b.locals[*local].ty;
                                if hold_for(*mode, local_ty) == Hold::Owned {
                                    take(b, *local)
                                } else {
                                    Expr {
                                        ty: local_ty.clone(),
                                        kind: ExprKind::Borrow(Place {
                                            root: *local,
                                            proj: vec![],
                                            ty: local_ty.clone(),
                                        }),
                                    }
                                }
                            })
                            .collect(),
                    ),
                },
            })
            .collect::<Vec<_>>();
        arms.push(ir::Arm {
            pat: Pat::Wild,
            guard: None,
            body: trap("E_NOT_CALLABLE", "invalid native function handle"),
        });
        Ok(Expr {
            ty: ty.clone(),
            kind: ExprKind::Block(ir::Block {
                stmts,
                tail: Some(Box::new(Expr {
                    ty,
                    kind: ExprKind::Match(Box::new(take(b, tag)), arms),
                })),
            }),
        })
    }
}

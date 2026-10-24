//! @ref LLP 0007#build-9-author-frictions--2026-10-24 — P69: closed callback dispatch, same native ABI boundary
use super::*;

impl Lower<'_> {
    pub(super) fn list_callback(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        name: &str,
        receiver: &ast::Expr,
        args: &[ast::Expr],
    ) -> R<Expr> {
        use ir::ListCallback::*;
        let op = match name {
            "list.map" => Map,
            "list.filter" => Filter,
            "list.any" => Any,
            "list.all" => All,
            "list.fold" => Fold,
            "list.each" => Each,
            "list.find" => Find,
            _ => SortBy,
        };
        let callback = args.last().unwrap();
        let source = self.tables.ty(callback.id).unwrap();
        if !callbacks::scalar_callback(source, self.tables) {
            return refuse(
                callback.span,
                format!("{name}: callback outside synchronous scalar native ABI"),
            );
        }
        let STy::Fn {
            params,
            param_modes,
            ret,
            ..
        } = source.clone()
        else {
            unreachable!()
        };
        let receiver_ty = self.node_ty(receiver.id, receiver.span)?;
        let mode = if op == SortBy {
            Hold::MutRef
        } else {
            Hold::Ref
        };
        let xs = self.argument(
            b,
            e,
            receiver,
            &receiver_ty,
            mode,
            &args.iter().collect::<Vec<_>>(),
        )?;
        if matches!(xs.kind, ExprKind::Reserved(..)) {
            return refuse(
                receiver.span,
                format!("{name}: callback receiver across an object reservation"),
            );
        }
        let held = self.held.len();
        self.hold(&xs, receiver);
        let local = self.temp_local(b, "callback_list", receiver_ty);
        b.locals[local].hold = mode;
        let mut stmts = vec![ir::Stmt::Let(Pat::Bind(local), xs)];
        let mut values = vec![];
        if op == Fold {
            let value = self.expr(b, &args[0])?;
            let acc = self.temp_local(b, "accumulator", value.ty.clone());
            stmts.push(ir::Stmt::Let(Pat::Bind(acc), value));
            values.push(acc);
        }
        let direct = if matches!(callback.kind, E::Path(_)) {
            match self.tables.res(callback.id) {
                Some(Res::Def(def)) if self.fns.contains_key(&def) => {
                    self.function_handle(def, callback.span)?;
                    self.fns.get(&def).copied()
                }
                _ => None,
            }
        } else {
            None
        };
        let tag = if direct.is_none() {
            let value = self.expr(b, callback)?;
            let local = self.temp_local(b, "callback_tag", value.ty.clone());
            stmts.push(ir::Stmt::Let(Pat::Bind(local), value));
            Some(local)
        } else {
            None
        };
        self.held.truncate(held);
        let target = if let Some(index) = direct {
            ir::CallbackTarget::Static(index)
        } else {
            let mut candidates = self
                .fns
                .iter()
                .filter_map(|(def, index)| {
                    let sig = &self.tables.fn_sigs[def];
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
                                    && (*mode == ParamMode::Own)
                                        == (*expected_mode == ParamMode::Own)
                            },
                        ))
                    .then_some(*index)
                })
                .collect::<Vec<_>>();
            candidates.sort();
            if candidates.is_empty() {
                return refuse(callback.span, "callback has no native targets");
            }
            let set = self
                .program
                .callback_sets
                .iter()
                .position(|set| set == &candidates)
                .unwrap_or_else(|| {
                    self.program.callback_sets.push(candidates);
                    self.program.callback_sets.len() - 1
                });
            ir::CallbackTarget::Dynamic(set)
        };
        let place = Place {
            root: local,
            proj: vec![],
            ty: b.locals[local].ty.clone(),
        };
        let mut operands = vec![Expr {
            ty: place.ty.clone(),
            kind: if mode == Hold::MutRef {
                ExprKind::BorrowMut(place)
            } else {
                ExprKind::Borrow(place)
            },
        }];
        operands.extend(values.iter().map(|id| take(b, *id)));
        if let Some(tag) = tag {
            operands.push(take(b, tag));
        }
        Ok(Expr {
            ty: ty.clone(),
            kind: ExprKind::Block(ir::Block {
                stmts,
                tail: Some(Box::new(Expr {
                    ty,
                    kind: ExprKind::Builtin(Builtin::ListCallback(op, target), operands),
                })),
            }),
        })
    }
}

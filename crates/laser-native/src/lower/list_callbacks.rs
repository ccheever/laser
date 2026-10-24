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
        let STy::Fn { params, ret, .. } = source.clone() else {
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
        let tag_value = self.expr(b, callback)?;
        let tag = self.temp_local(b, "callback_tag", tag_value.ty.clone());
        stmts.push(ir::Stmt::Let(Pat::Bind(tag), tag_value));
        self.held.truncate(held);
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
                    && sig
                        .params
                        .iter()
                        .zip(&params)
                        .all(|((_, mode, actual), expected)| {
                            *mode != ParamMode::Inout && actual == expected
                        }))
                .then_some(*index)
            })
            .collect::<Vec<_>>();
        candidates.sort();
        let mut arms = vec![];
        for index in candidates {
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
            arms.push(ir::Arm {
                pat: Pat::Int(index as i128),
                guard: None,
                body: Expr {
                    ty: ty.clone(),
                    kind: ExprKind::Builtin(Builtin::ListCallback(op, index), operands),
                },
            });
        }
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

//! Constructors and calls: record literals and updates, enum variants,
//! user functions and methods, and the library operations the slice knows,
//! each lowered with the argument modes sema checked.

use super::*;

impl Lower<'_> {
    /// The value of a shorthand or explicit field initializer, in sema's shape.
    fn initializer(&mut self, b: &mut Body, f: &ast::FieldInit) -> R<Expr> {
        match &f.value {
            Some(v) => self.expr(b, v),
            None => self.expr(b, &shorthand(f)),
        }
    }

    /// `Point { x, y }` or a record-shaped variant. Pilot evaluates fields as
    /// written; when that differs from declaration order the values are held
    /// in locals first, so both emitters can build the value positionally.
    pub(super) fn record(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        path: &ast::Path,
        fields: &[ast::FieldInit],
    ) -> R<Expr> {
        let def = match self.tables.res(path.id).or_else(|| self.tables.res(e.id)) {
            Some(Res::Def(d)) => d,
            _ => return refuse(e.span, "an unresolved record constructor"),
        };
        let variant = if self.tables.def(def).kind == DefKind::Variant {
            Some(self.variant_index(def, e.span)?)
        } else if matches!(ty, Ty::Record(_)) {
            None
        } else {
            return refuse(e.span, "constructing this type");
        };
        let names: Vec<String> = match variant {
            Some(_) => self
                .tables
                .fields
                .get(&def)
                .into_iter()
                .flatten()
                .map(|(n, _)| n.clone())
                .collect(),
            None => self.program.records[match ty {
                Ty::Record(r) => r,
                _ => unreachable!(),
            }]
            .fields
            .iter()
            .map(|(n, _)| n.clone())
            .collect(),
        };
        let mut written = vec![];
        for f in fields {
            let Some(pos) = names.iter().position(|n| *n == f.name.name) else {
                return refuse(f.span, format!("the field {}", f.name.name));
            };
            written.push((pos, self.initializer(b, f)?));
        }
        let in_order = written.iter().enumerate().all(|(i, (pos, _))| i == *pos)
            && written.len() == names.len();
        let mut stmts = vec![];
        let values = if in_order {
            written.into_iter().map(|(_, v)| v).collect()
        } else {
            let mut held: Vec<Option<Expr>> = vec![None; names.len()];
            for (pos, value) in written {
                let t = value.ty.clone();
                let local = self.temp_local(b, &names[pos], t.clone());
                stmts.push(ir::Stmt::Let(Pat::Bind(local), value));
                let place = Place {
                    root: local,
                    proj: vec![],
                    ty: t.clone(),
                };
                let use_ = if t.is_scalar() { Use::Copy } else { Use::Move };
                held[pos] = Some(Expr {
                    ty: t,
                    kind: ExprKind::Read(place, use_),
                });
            }
            held.into_iter()
                .map(|v| {
                    v.ok_or_else(|| Unsupported {
                        span: e.span,
                        what: "a record missing a field".into(),
                    })
                })
                .collect::<R<Vec<_>>>()?
        };
        let kind = match variant {
            Some(v) => ExprKind::Variant(v, values),
            None => ExprKind::Tuple(values),
        };
        let value = Expr {
            ty: ty.clone(),
            kind,
        };
        Ok(if stmts.is_empty() {
            value
        } else {
            Expr {
                ty,
                kind: ExprKind::Block(ir::Block {
                    stmts,
                    tail: Some(Box::new(value)),
                }),
            }
        })
    }

    /// `{ ..base, f: v }`: the base, then each field assigned as written,
    /// which is Pilot's evaluation order.
    pub(super) fn record_update(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        base: &ast::Expr,
        fields: &[ast::FieldInit],
    ) -> R<Expr> {
        if !matches!(ty, Ty::Record(_)) {
            return refuse(e.span, "updating this type");
        }
        let base = match self.place(b, base)? {
            Some(place) => self.read(b, place, base.id),
            None => self.expr(b, base)?,
        };
        let holder = self.temp_local(b, "upd", ty.clone());
        let mut stmts = vec![ir::Stmt::Let(Pat::Bind(holder), base)];
        for f in fields {
            let Some((index, field_ty)) = self.field(&ty, &f.name.name) else {
                return refuse(f.span, format!("the field {}", f.name.name));
            };
            let value = self.initializer(b, f)?;
            let place = Place {
                root: holder,
                proj: vec![Proj::TupleField(index)],
                ty: field_ty,
            };
            stmts.push(ir::Stmt::Assign(place, value));
        }
        let whole = Place {
            root: holder,
            proj: vec![],
            ty: ty.clone(),
        };
        Ok(Expr {
            ty: ty.clone(),
            kind: ExprKind::Block(ir::Block {
                stmts,
                tail: Some(Box::new(Expr {
                    ty,
                    kind: ExprKind::Read(whole, Use::Move),
                })),
            }),
        })
    }

    pub(super) fn variant_index(&self, def: DefId, span: Span) -> R<usize> {
        let info = self.tables.def(def);
        let parent = info.parent.filter(|p| self.tables.variants.contains_key(p));
        let parent = parent.or_else(|| {
            self.tables
                .variants
                .iter()
                .find(|(_, vs)| vs.iter().any(|(v, _)| *v == def))
                .map(|(p, _)| *p)
        });
        parent
            .and_then(|p| self.tables.variants[&p].iter().position(|(v, _)| *v == def))
            .ok_or_else(|| Unsupported {
                span,
                what: format!("the variant {}", info.name),
            })
    }

    pub(super) fn call(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        callee: &ast::Expr,
        args: &[ast::Expr],
    ) -> R<Expr> {
        if let Some(&local) = self.olds.get(&e.id) {
            let place = Place {
                root: local,
                proj: vec![],
                ty: ty.clone(),
            };
            return Ok(self.read(b, place, e.id));
        }
        let E::Path(path) = &callee.kind else {
            return refuse(callee.span, "calling a computed function");
        };
        let def = match self
            .tables
            .res(path.id)
            .or_else(|| self.tables.res(callee.id))
        {
            Some(Res::Def(d)) => d,
            _ => return refuse(callee.span, "an unresolved callee"),
        };
        let info = self.tables.def(def);
        if info.kind == DefKind::Variant {
            let payload = args
                .iter()
                .map(|a| self.expr(b, a))
                .collect::<R<Vec<_>>>()?;
            let index = self.variant_index(def, callee.span)?;
            return Ok(Expr {
                ty,
                kind: ExprKind::Variant(index, payload),
            });
        }
        if let Some(name) = info.builtin.clone() {
            return self.builtin(b, e, ty, &name, None, args);
        }
        let Some(&index) = self.fns.get(&def) else {
            return refuse(callee.span, format!("calling {}", info.name));
        };
        let sig = self.tables.fn_sigs[&def].clone();
        let mut lowered = vec![];
        for (arg, (_, mode, pty)) in args.iter().zip(&sig.params) {
            let pty = self.ty(pty, arg.span)?;
            lowered.push(self.argument(b, arg, &pty, hold_for(*mode, &pty))?);
        }
        Ok(Expr {
            ty,
            kind: ExprKind::Call(index, lowered),
        })
    }

    pub(super) fn method(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        receiver: &ast::Expr,
        method: &ast::Ident,
        args: &[ast::Expr],
    ) -> R<Expr> {
        let Some(res) = self.tables.methods.get(&e.id).cloned() else {
            return refuse(method.span, format!("the method {}", method.name));
        };
        let receiver = res.self_mode.is_some().then_some(receiver);
        if let Some(name) = self.tables.def(res.fn_def).builtin.clone() {
            return self.builtin(b, e, ty, &name, receiver, args);
        }
        let Some(&index) = self.fns.get(&res.fn_def) else {
            return refuse(method.span, format!("the method {}", method.name));
        };
        let sig = self.tables.fn_sigs[&res.fn_def].clone();
        let mut lowered = vec![];
        if let (Some(receiver), Some(mode)) = (receiver, sig.self_mode) {
            let rty = self.node_ty(receiver.id, receiver.span)?;
            lowered.push(self.argument(b, receiver, &rty, hold_for(mode, &rty))?);
        }
        for (arg, (_, mode, pty)) in args.iter().zip(&sig.params) {
            let pty = self.ty(pty, arg.span)?;
            lowered.push(self.argument(b, arg, &pty, hold_for(*mode, &pty))?);
        }
        Ok(Expr {
            ty,
            kind: ExprKind::Call(index, lowered),
        })
    }

    fn builtin(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        name: &str,
        receiver: Option<&ast::Expr>,
        args: &[ast::Expr],
    ) -> R<Expr> {
        let operands: Vec<&ast::Expr> = receiver.into_iter().chain(args).collect();
        if let Some(variant) = self.variant_method(b, e, &ty, name, &operands)? {
            return Ok(variant);
        }
        let int_op = name.strip_prefix("int.").and_then(ir::IntOp::from_name);
        let (op, holds): (Builtin, &[Hold]) = match name {
            _ if int_op.is_some() => {
                let op = int_op.unwrap();
                (Builtin::Int(op), &[Hold::Owned, Hold::Owned][..op.arity()])
            }
            "list.empty" => (Builtin::ListEmpty, &[]),
            "list.push" => (Builtin::ListPush, &[Hold::MutRef, Hold::Owned]),
            "list.len" | "view.len" => (Builtin::Len, &[Hold::Ref]),
            "string.bytes" => (Builtin::StrBytes, &[Hold::Ref]),
            "bytes.to_list" => (Builtin::BytesToList, &[Hold::Ref]),
            "bytes.from_list" => (Builtin::BytesFromList, &[Hold::Owned]),
            "string.from_utf8" => (Builtin::StrFromUtf8, &[Hold::Owned]),
            "option.is_none" => (Builtin::IsNone, &[Hold::Ref]),
            "option.is_some" => (Builtin::IsSome, &[Hold::Ref]),
            "derive.clone" => (Builtin::Clone, &[Hold::Ref]),
            "console.print" => (Builtin::Print, &[Hold::Owned, Hold::Ref]),
            "int.to_string" => (Builtin::IntToString, &[Hold::Owned]),
            "string.concat" => (Builtin::StrConcat, &[Hold::Ref, Hold::Ref]),
            _ => return refuse(e.span, format!("the library function {name}")),
        };
        if operands.len() != holds.len() {
            return refuse(e.span, format!("{name} with these arguments"));
        }
        let mut lowered = vec![];
        for (operand, hold) in operands.into_iter().zip(holds) {
            let operand_ty = self.node_ty(operand.id, operand.span)?;
            lowered.push(match hold {
                // A view receiver is already a reference value.
                Hold::Ref if matches!(operand_ty, Ty::View(_)) => self.expr(b, operand)?,
                _ => self.argument(b, operand, &operand_ty, *hold)?,
            });
        }
        Ok(Expr {
            ty,
            kind: ExprKind::Builtin(op, lowered),
        })
    }

    /// `Option` and `Result` helpers, lowered to the `match` each one is, so
    /// neither emitter needs them. Operands evaluate first, as in Pilot.
    fn variant_method(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: &Ty,
        name: &str,
        operands: &[&ast::Expr],
    ) -> R<Option<Expr>> {
        let (tested, kept, missing): (usize, Option<usize>, Missing) = match (name, operands.len())
        {
            ("result.is_ok", 1) => (0, None, Missing::Bool),
            ("result.is_err", 1) => (1, None, Missing::Bool),
            ("option.unwrap", 1) => (1, None, Missing::Trap("E_UNWRAP_NONE", "unwrap on None")),
            ("result.unwrap", 1) => (0, None, Missing::Trap("E_UNWRAP_ERR", "unwrap on Err")),
            ("option.unwrap_or", 2) => (1, None, Missing::Operand),
            ("option.ok_or", 2) => (1, Some(0), Missing::Wrapped(1)),
            ("result.ok", 1) => (0, Some(1), Missing::Wrapped(0)),
            ("result.err", 1) => (1, Some(1), Missing::Wrapped(0)),
            _ => return Ok(None),
        };
        let subject_ty = self.node_ty(operands[0].id, operands[0].span)?;
        let arm = |pat, body| ir::Arm {
            pat,
            guard: None,
            body,
        };
        if let Missing::Bool = missing {
            let subject = self.reference(b, operands[0])?;
            let yes = Expr {
                ty: Ty::Bool,
                kind: ExprKind::Bool(true),
            };
            let no = Expr {
                ty: Ty::Bool,
                kind: ExprKind::Bool(false),
            };
            let arms = vec![
                arm(Pat::Variant(tested, vec![Pat::Wild]), yes),
                arm(Pat::Wild, no),
            ];
            return Ok(Some(Expr {
                ty: ty.clone(),
                kind: ExprKind::Match(Box::new(subject), arms),
            }));
        }
        let mut stmts = vec![];
        let mut held = vec![];
        for (operand, name) in operands.iter().zip(["subject", "other"]) {
            let value = self.expr(b, operand)?;
            let local = self.temp_local(b, name, value.ty.clone());
            stmts.push(ir::Stmt::Let(Pat::Bind(local), value));
            held.push(local);
        }
        let payload = self.payload(&subject_ty, tested, e.span)?;
        let x = self.temp_local(b, "x", payload[0].clone());
        let found = match kept {
            None => take(b, x),
            Some(v) => Expr {
                ty: ty.clone(),
                kind: ExprKind::Variant(v, vec![take(b, x)]),
            },
        };
        let absent = match missing {
            Missing::Trap(code, message) => trap(code, message),
            Missing::Operand => take(b, held[1]),
            Missing::Wrapped(v) => Expr {
                ty: ty.clone(),
                kind: ExprKind::Variant(v, held.get(1).map(|o| take(b, *o)).into_iter().collect()),
            },
            Missing::Bool => unreachable!(),
        };
        let arms = vec![
            arm(Pat::Variant(tested, vec![Pat::Bind(x)]), found),
            arm(Pat::Wild, absent),
        ];
        let matched = Expr {
            ty: ty.clone(),
            kind: ExprKind::Match(Box::new(take(b, held[0])), arms),
        };
        Ok(Some(Expr {
            ty: ty.clone(),
            kind: ExprKind::Block(ir::Block {
                stmts,
                tail: Some(Box::new(matched)),
            }),
        }))
    }
}

/// What a variant helper yields when the tested variant is absent.
enum Missing {
    Bool,
    Trap(&'static str, &'static str),
    /// The second operand, as is.
    Operand,
    /// This variant, carrying the second operand if there is one.
    Wrapped(usize),
}

/// The expression sema checks for a shorthand `{ name }` initializer.
fn shorthand(f: &ast::FieldInit) -> ast::Expr {
    ast::Expr {
        id: f.id,
        span: f.span,
        kind: E::Path(ast::Path {
            id: f.name.id,
            span: f.span,
            segments: vec![ast::PathSegment {
                name: f.name.clone(),
                args: vec![],
            }],
        }),
    }
}

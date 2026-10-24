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
        } else if matches!(ty, Ty::Record(_) | Ty::Object(_)) {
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
                Ty::Record(r) | Ty::Object(r) => r,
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

    /// `{ ..base, f: v }` on an object allocates a new object. Pilot holds a
    /// read reservation on the base object while the written fields
    /// evaluate, then copies the base's other fields into the new one.
    fn object_update(
        &mut self,
        b: &mut Body,
        ty: Ty,
        base: &ast::Expr,
        fields: &[ast::FieldInit],
    ) -> R<Expr> {
        let Ty::Object(r) = ty else { unreachable!() };
        let base = match self.place(b, base)? {
            Some(place) => self.read(b, place, base)?,
            None => self.expr(b, base)?,
        };
        let handle = self.temp_local(b, "base", ty.clone());
        let declared = self.program.records[r].fields.clone();
        let mut written: Vec<Option<LocalId>> = vec![None; declared.len()];
        let mut stmts = vec![];
        for f in fields {
            let Some(pos) = declared.iter().position(|(n, _)| *n == f.name.name) else {
                return refuse(f.span, format!("the field {}", f.name.name));
            };
            let value = self.initializer(b, f)?;
            let local = self.temp_local(b, &f.name.name, value.ty.clone());
            stmts.push(ir::Stmt::Let(Pat::Bind(local), value));
            written[pos] = Some(local);
        }
        let values = written
            .iter()
            .enumerate()
            .map(|(i, w)| match w {
                Some(local) => take(b, *local),
                None => {
                    let place = Place {
                        root: handle,
                        proj: vec![Proj::TupleField(i)],
                        ty: declared[i].1.clone(),
                    };
                    let use_ = if place.ty.is_scalar() {
                        Use::Copy
                    } else {
                        Use::Clone
                    };
                    Expr {
                        ty: place.ty.clone(),
                        kind: ExprKind::Read(place, use_),
                    }
                }
            })
            .collect();
        let fresh = Expr {
            ty: ty.clone(),
            kind: ExprKind::Block(ir::Block {
                stmts,
                tail: Some(Box::new(Expr {
                    ty: ty.clone(),
                    kind: ExprKind::Tuple(values),
                })),
            }),
        };
        let whole = Place {
            root: handle,
            proj: vec![],
            ty: ty.clone(),
        };
        Ok(Expr {
            ty: ty.clone(),
            kind: ExprKind::Block(ir::Block {
                stmts: vec![ir::Stmt::Let(Pat::Bind(handle), base)],
                tail: Some(Box::new(Expr {
                    ty,
                    kind: ExprKind::Guard(ir::Resv::Read, whole, vec![], Box::new(fresh)),
                })),
            }),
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
        if let Ty::Object(_) = ty {
            return self.object_update(b, ty, base, fields);
        }
        if !matches!(ty, Ty::Record(_)) {
            return refuse(e.span, "updating this type");
        }
        let base = match self.place(b, base)? {
            Some(place) => self.read(b, place, base)?,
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
            stmts.push(ir::Stmt::Assign(place, value, None));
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
            return self.read(b, place, e);
        }
        if self.tables.res(e.id).is_none() {
            return self.callback_call(b, ty, callee, args);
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
        let held = self.held.len();
        for (i, (arg, (_, mode, pty))) in args.iter().zip(&sig.params).enumerate() {
            self.refuse_read_scoped(b, arg)?;
            if *mode == ParamMode::Inout {
                self.refuse_buffer_view_write(b, arg)?;
            }
            let pty = self.ty(pty, arg.span)?;
            let later: Vec<_> = args[i + 1..].iter().collect();
            let value = self.argument(b, e, arg, &pty, hold_for(*mode, &pty), &later)?;
            self.hold(&value, arg);
            lowered.push(value);
        }
        self.held.truncate(held);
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
        for operand in receiver.into_iter().chain(args) {
            self.refuse_read_scoped(b, operand)?;
        }
        let held = self.held.len();
        if let (Some(receiver), Some(mode)) = (receiver, sig.self_mode) {
            if mode == ParamMode::Inout {
                self.refuse_buffer_view_write(b, receiver)?;
            }
            let rty = self.node_ty(receiver.id, receiver.span)?;
            let later: Vec<_> = args.iter().collect();
            let value = self.argument(b, e, receiver, &rty, hold_for(mode, &rty), &later)?;
            self.hold(&value, receiver);
            lowered.push(value);
        }
        for (i, (arg, (_, mode, pty))) in args.iter().zip(&sig.params).enumerate() {
            if *mode == ParamMode::Inout {
                self.refuse_buffer_view_write(b, arg)?;
            }
            let pty = self.ty(pty, arg.span)?;
            let later: Vec<_> = args[i + 1..].iter().collect();
            let value = self.argument(b, e, arg, &pty, hold_for(*mode, &pty), &later)?;
            self.hold(&value, arg);
            lowered.push(value);
        }
        self.held.truncate(held);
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
        if matches!(
            name,
            "list.map"
                | "list.filter"
                | "list.any"
                | "list.all"
                | "list.fold"
                | "list.each"
                | "list.find"
                | "list.sort_by"
        ) {
            return self.list_callback(b, e, ty, name, receiver.unwrap(), args);
        }
        if self.host && name == "console.output" {
            return refuse(
                e.span,
                "console.output on host Console (only fake capture is lowered)",
            );
        }
        if self.host
            && matches!(
                name,
                "fs.write_dir" | "dir.write" | "dir.create" | "dir.remove" | "dir.sub" | "dir.list"
            )
        {
            return refuse(
                e.span,
                format!("{name}: native host mutation/narrowing is not lowered"),
            );
        }
        let operands: Vec<&ast::Expr> = receiver.into_iter().chain(args).collect();
        // Pilot displays elements before joining. Until native display exists
        // for every value, only strings have the same representation directly.
        if name == "list.join"
            && !matches!(self.node_ty(operands[0].id, e.span)?, Ty::List(t) if *t == Ty::Str)
        {
            return refuse(e.span, "list.join on non-string elements");
        }
        if let Some(variant) = self.variant_method(b, e, &ty, name, &operands)? {
            return Ok(variant);
        }
        // `is_empty` is `len() == 0`.
        if let Some(family) = name.strip_suffix(".is_empty") {
            if matches!(family, "list" | "view" | "bytes" | "string") && operands.len() == 1 {
                let len = match family {
                    "string" => "string.byte_len".to_string(),
                    _ => format!("{family}.len"),
                };
                let len = self.builtin(b, e, Ty::Int(IntKind::Size), &len, receiver, args)?;
                let zero = Expr {
                    ty: Ty::Int(IntKind::Size),
                    kind: ExprKind::Int(0),
                };
                return Ok(Expr {
                    ty,
                    kind: ExprKind::Compare(ir::CmpOp::Eq, Box::new(len), Box::new(zero)),
                });
            }
        }
        if matches!(name, "bytes.view" | "string.view") && operands.len() == 1 {
            let inner = self.reference(b, operands[0])?;
            return Ok(Expr {
                ty,
                kind: ExprKind::ViewOf(Box::new(inner)),
            });
        }
        let int_op = name.strip_prefix("int.").and_then(ir::IntOp::from_name);
        let (op, holds): (Builtin, &[Hold]) = match name {
            _ if int_op.is_some() => {
                let op = int_op.unwrap();
                (Builtin::Int(op), &[Hold::Owned, Hold::Owned][..op.arity()])
            }
            "bytes.slice" => (Builtin::BytesSlice, &[Hold::Ref, Hold::Owned, Hold::Owned]),
            "bytes.get" => (Builtin::BytesGet, &[Hold::Ref, Hold::Owned]),
            "list.clear" => (Builtin::ListClear, &[Hold::MutRef]),
            "list.reverse" => (Builtin::ListReverse, &[Hold::MutRef]),
            "list.empty" => (Builtin::ListEmpty, &[]),
            "list.last" => (Builtin::ListLast, &[Hold::Ref]),
            "list.insert" => (
                Builtin::ListInsert,
                &[Hold::MutRef, Hold::Owned, Hold::Owned],
            ),
            "list.remove" => (Builtin::ListRemove, &[Hold::MutRef, Hold::Owned]),
            "list.get" => (Builtin::ListGet, &[Hold::Ref, Hold::Owned]),
            "list.first" => (Builtin::ListFirst, &[Hold::Ref]),
            "list.contains" => (Builtin::ListContains, &[Hold::Ref, Hold::Ref]),
            "list.index_of" => (Builtin::ListIndexOf, &[Hold::Ref, Hold::Ref]),
            "list.sort" => (Builtin::ListSort, &[Hold::MutRef]),
            "list.take" => (Builtin::ListTake, &[Hold::Ref, Hold::Owned]),
            "list.skip" => (Builtin::ListSkip, &[Hold::Ref, Hold::Owned]),
            "list.zip" => (Builtin::ListZip, &[Hold::Ref, Hold::Ref]),
            "list.enumerate" => (Builtin::ListEnumerate, &[Hold::Ref]),
            "list.pop" => (Builtin::ListPop, &[Hold::MutRef]),
            "list.push" => (Builtin::ListPush, &[Hold::MutRef, Hold::Owned]),
            "list.extend" => (Builtin::ListExtend, &[Hold::MutRef, Hold::Owned]),
            "list.join" => (Builtin::ListJoin, &[Hold::Ref, Hold::Ref]),
            // @ref LLP 0007#first-native-path--2026-10-22 — P32: borrow the source; own the copy
            "list.slice" => (Builtin::ListSlice, &[Hold::Ref, Hold::Owned, Hold::Owned]),
            "int.parse" | "int.try_from" => {
                let Ty::Option(target) = &ty else {
                    return refuse(e.span, "an integer conversion without an Option result");
                };
                let Ty::Int(kind) = **target else {
                    return refuse(e.span, "a conversion to a non-integer type");
                };
                if name == "int.parse" {
                    (Builtin::IntParse(kind), &[Hold::Ref])
                } else {
                    (Builtin::IntTryFrom(kind), &[Hold::Owned])
                }
            }
            "list.len" | "view.len" | "bytes.len" | "string.byte_len" => {
                (Builtin::Len, &[Hold::Ref])
            }
            "string.strip_prefix" => (Builtin::StrStripPrefix, &[Hold::Ref, Hold::Ref]),
            "string.strip_suffix" => (Builtin::StrStripSuffix, &[Hold::Ref, Hold::Ref]),
            "string.slice" => (Builtin::StrSlice, &[Hold::Ref, Hold::Owned, Hold::Owned]),
            "string.bytes" => (Builtin::StrBytes, &[Hold::Ref]),
            "bytes.to_list" => (Builtin::BytesToList, &[Hold::Ref]),
            "list.to_bytes" | "bytes.from_list" => (Builtin::BytesFromList, &[Hold::Owned]),
            "string.from_utf8" => (Builtin::StrFromUtf8, &[Hold::Owned]),
            "option.is_none" => (Builtin::IsNone, &[Hold::Ref]),
            "option.is_some" => (Builtin::IsSome, &[Hold::Ref]),
            "derive.clone" => (Builtin::Clone, &[Hold::Ref]),
            "caps.fake" => (Builtin::CapsFake, &[]),
            "console.output" => (Builtin::ConsoleOutput, &[Hold::Owned]),
            "env.set" => (Builtin::EnvSet, &[Hold::Owned, Hold::Ref, Hold::Ref]),
            "args.set_for_test" => (Builtin::ArgsSet, &[Hold::Owned, Hold::Ref]),
            "fs.seed" => (Builtin::FsSeed, &[Hold::Owned, Hold::Ref, Hold::Ref]),
            "fs.write_dir" => (Builtin::FsWriteDir, &[Hold::Owned, Hold::Ref]),
            "dir.write" => (Builtin::DirWrite, &[Hold::Ref, Hold::Ref, Hold::Ref]),
            "dir.create" => (Builtin::DirCreate, &[Hold::Ref, Hold::Ref]),
            "dir.remove" => (Builtin::DirRemove, &[Hold::Ref, Hold::Ref]),
            "dir.sub" => (Builtin::DirSub, &[Hold::Ref, Hold::Ref]),
            "dir.read_only" => (Builtin::DirReadOnly, &[Hold::Ref]),
            "dir.list" => (Builtin::DirList, &[Hold::Ref]),
            "dir.metadata" => {
                return refuse(
                    e.span,
                    format!("{name}: native fake directory inspection is not lowered"),
                );
            }
            "args.list" => (Builtin::ArgsList, &[Hold::Owned]),
            "env.get" => (Builtin::EnvGet, &[Hold::Owned, Hold::Ref]),
            "fs.read_dir" => (Builtin::FsReadDir, &[Hold::Owned, Hold::Ref]),
            "dir.read" => (Builtin::DirRead, &[Hold::Ref, Hold::Ref]),
            "console.print" => (Builtin::Print, &[Hold::Owned, Hold::Ref]),
            "number.from_i53" => (Builtin::NumberFromInt, &[Hold::Owned]),
            "number.to_f64" => (Builtin::NumberToFloat, &[Hold::Ref]),
            "json.print" => (Builtin::JsonPrint, &[Hold::Ref, Hold::MutRef]),
            "float.is_nan" => (Builtin::FloatIsNan, &[Hold::Owned]),
            "float.to_string" => (Builtin::FloatToString, &[Hold::Owned]),
            "int.to_string" => (Builtin::IntToString, &[Hold::Owned]),
            "string.repeat" => (Builtin::StrRepeat, &[Hold::Ref, Hold::Owned]),
            "string.split" => (Builtin::StrSplit, &[Hold::Ref, Hold::Ref]),
            "string.starts_with" => (Builtin::StrStartsWith, &[Hold::Ref, Hold::Ref]),
            "string.ends_with" => (Builtin::StrEndsWith, &[Hold::Ref, Hold::Ref]),
            "string.concat" => (Builtin::StrConcat, &[Hold::Ref, Hold::Ref]),
            "view.to_bytes" | "view.to_list" => (Builtin::ViewToList, &[Hold::Ref]),
            _ => return refuse(e.span, format!("the library function {name}")),
        };
        if operands.len() != holds.len() {
            return refuse(e.span, format!("{name} with these arguments"));
        }
        let mut lowered = vec![];
        let held = self.held.len();
        for (i, (operand, hold)) in operands.iter().copied().zip(holds).enumerate() {
            if *hold == Hold::MutRef {
                if matches!(op, Builtin::ListPush | Builtin::ListExtend)
                    && self.has_buffer_view(b, operand)
                {
                    return refuse(
                        operand.span,
                        format!(
                            "{name} with buffer view backing: native cannot borrow across list growth"
                        ),
                    );
                }
                self.refuse_buffer_view_write(b, operand)?;
            }
            let operand_ty = self.node_ty(operand.id, operand.span)?;
            let value = match hold {
                // A view receiver is already a reference value.
                Hold::Ref if matches!(operand_ty, Ty::View(_)) => self.expr(b, operand)?,
                _ => self.argument(b, e, operand, &operand_ty, *hold, &operands[i + 1..])?,
            };
            self.hold(&value, operand);
            lowered.push(value);
        }
        self.held.truncate(held);
        // @ref LLP 0007#q3-parser-native-performance--2026-10-23 — P56: len has no later operand or reentrant body
        if op == Builtin::Len {
            if let ExprKind::Reserved(ir::Resv::Read, inner) = &lowered[0].kind {
                if let ExprKind::Borrow(place) = &inner.kind {
                    if !self
                        .root_def(b, place)
                        .is_some_and(|d| self.tables.read_bindings.contains(&d))
                    {
                        lowered[0] = *inner.clone();
                    }
                }
            }
        }
        // @ref LLP 0007#build-6-append-and-lowering--2026-10-23 — P61: the leaf byte copy needs no owned source, but keeps its access checks
        let mut op = op;
        if op == Builtin::ListExtend && lowered[0].ty == Ty::List(Box::new(Ty::Int(IntKind::U8))) {
            let source = match &lowered[1].kind {
                ExprKind::Builtin(Builtin::BytesToList | Builtin::Clone, args) => {
                    Some(args[0].clone())
                }
                ExprKind::Read(p, Use::Clone) => Some(Expr {
                    ty: p.ty.clone(),
                    kind: ExprKind::Borrow(p.clone()),
                }),
                ExprKind::List(xs) if xs.iter().all(|e| matches!(e.kind, ExprKind::Int(_))) => {
                    let bytes = xs
                        .iter()
                        .map(|e| match e.kind {
                            ExprKind::Int(n) => n as u8,
                            _ => unreachable!(),
                        })
                        .collect();
                    Some(Expr {
                        ty: Ty::Bytes,
                        kind: ExprKind::BorrowTemp(Box::new(Expr {
                            ty: Ty::Bytes,
                            kind: ExprKind::Bytes(bytes),
                        })),
                    })
                }
                _ => None,
            };
            if let Some(source) = source {
                lowered[1] = source;
                op = Builtin::ByteExtend;
            }
        }
        let op = if op == Builtin::StrConcat && matches!(lowered[0].kind, ExprKind::BorrowTemp(_)) {
            let ExprKind::BorrowTemp(value) = lowered.remove(0).kind else {
                unreachable!()
            };
            lowered.insert(0, *value);
            Builtin::StrAppend
        } else {
            op
        };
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
pub(super) fn shorthand(f: &ast::FieldInit) -> ast::Expr {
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

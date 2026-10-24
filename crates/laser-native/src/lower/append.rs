//! @ref LLP 0007#build-6-append-and-lowering--2026-10-23 — P61 extends P53 without exposing an early mutation
use super::*;

impl Lower<'_> {
    pub(super) fn reuse_concat(
        &self,
        b: &Body,
        target: &Place,
        syntax: &ast::Expr,
        value: &mut Expr,
    ) {
        // A shared object handle still permits writes to its cell's fields.
        if target.ty != Ty::Str
            || (b.locals[target.root].hold == Hold::Ref && !self.crosses(b, target))
        {
            return;
        }
        let Some(root) = self.root_def(b, target) else {
            return;
        };
        let mut suffixes = vec![];
        let mut base = syntax;
        let template = matches!(syntax.kind, E::Template(_));
        if let E::Template(parts) = &syntax.kind {
            let mut parts = parts
                .iter()
                .filter(|p| !matches!(p, ast::TemplatePart::Str(s) if s.is_empty()));
            if !matches!(parts.next(), Some(ast::TemplatePart::Expr(_))) {
                return;
            }
            suffixes.extend(parts.map(|p| match p {
                ast::TemplatePart::Str(_) => None,
                ast::TemplatePart::Expr(e) => Some(e),
            }));
        } else {
            while let E::MethodCall { receiver, args, .. } = &base.kind {
                if !self.tables.methods.get(&base.id).is_some_and(|m| {
                    self.tables.def(m.fn_def).builtin.as_deref() == Some("string.concat")
                }) || args.len() != 1
                {
                    break;
                }
                suffixes.push(Some(&args[0]));
                base = receiver;
            }
            suffixes.reverse();
        }
        if suffixes.is_empty()
            || self
                .mentions(|f| suffixes.iter().flatten().for_each(|e| walk(e, f)))
                .contains(&root)
        {
            return;
        }
        // Other roots can alias objects. Closed literal suffixes cannot call
        // back into the program or observe the temporarily taken field.
        let literals = suffixes
            .iter()
            .all(|e| e.is_none_or(|e| matches!(e.kind, E::Lit(ast::Lit::Str(_)))));
        if self.crosses(b, target) && !literals {
            return;
        }
        fn split(e: &Expr, out: &mut Vec<Expr>, clone_base: bool) -> Option<Place> {
            match &e.kind {
                ExprKind::Builtin(Builtin::StrAppend, args) => {
                    let p = split(&args[0], out, clone_base)?;
                    out.push(args[1].clone());
                    Some(p)
                }
                // Templates start with an owned first hole. Object snapshots
                // still require the closed-literal proof above.
                ExprKind::Read(p, Use::Clone) if clone_base => Some(p.clone()),
                ExprKind::Builtin(Builtin::StrConcat, args) => {
                    let source = match &args[0].kind {
                        ExprKind::Borrow(p) => p,
                        // Object strings were snapshotted by P50. The literal
                        // suffix proof above makes that snapshot unnecessary.
                        ExprKind::BorrowTemp(e) => match &e.kind {
                            ExprKind::Read(p, Use::Clone) => p,
                            _ => return None,
                        },
                        _ => return None,
                    };
                    out.push(args[1].clone());
                    Some(source.clone())
                }
                _ => None,
            }
        }
        let mut args = vec![];
        let Some(source) = split(value, &mut args, literals || template) else {
            return;
        };
        if args.len() != suffixes.len() {
            return;
        }
        // Each concat or template append reads its suffix before the next.
        // P50's call-local proof does not cover those later suffixes. Keep
        // the original chain unless every extended borrow is still stable;
        // owned temporaries already preserve snapshots across object calls.
        for (i, arg) in args[..args.len() - 1].iter().enumerate() {
            let stable = match &arg.kind {
                ExprKind::BorrowTemp(_) => true,
                ExprKind::Borrow(p) => {
                    !self.crosses(b, p)
                        && self.root_def(b, p).is_some_and(|root| {
                            !self
                                .mentions(|f| {
                                    suffixes[i + 1..].iter().flatten().for_each(|e| walk(e, f))
                                })
                                .contains(&root)
                        })
                }
                _ => false,
            };
            if !stable {
                return;
            }
        }
        fn same_index(a: &Expr, b: &Expr) -> bool {
            match (&a.kind, &b.kind) {
                (ExprKind::Int(a), ExprKind::Int(b)) => a == b,
                (ExprKind::Read(a, Use::Copy), ExprKind::Read(b, Use::Copy)) => same_place(a, b),
                (ExprKind::Arith(op, k, a, b), ExprKind::Arith(oq, l, c, d)) => {
                    op == oq && k == l && same_index(a, c) && same_index(b, d)
                }
                _ => false,
            }
        }
        fn same_place(a: &Place, b: &Place) -> bool {
            a.root == b.root
                && a.proj.len() == b.proj.len()
                && a.proj.iter().zip(&b.proj).all(|(a, b)| match (a, b) {
                    (Proj::TupleField(a), Proj::TupleField(b)) => a == b,
                    // Pure indices can be evaluated twice, as Pilot does,
                    // before any suffix can change an index variable.
                    (Proj::Index(a), Proj::Index(b)) => same_index(a, b),
                    _ => false,
                })
        }
        let same = same_place(&source, target);
        if !same {
            return;
        }
        args.insert(
            0,
            Expr {
                ty: Ty::Str,
                kind: ExprKind::BorrowMut(source),
            },
        );
        value.kind = ExprKind::Builtin(Builtin::StrAppendPlace, args);
    }

    pub(super) fn materialize_assignment(
        &self,
        b: &mut Body,
        mut place: Place,
        stmts: &mut Vec<ir::Stmt>,
    ) -> Place {
        let Some(crossing) = self.program.crossing(&b.locals[place.root].ty, &place) else {
            return place;
        };
        let ty = self.program.steps(&b.locals[place.root].ty, &place)[crossing].clone();
        let handle = Place {
            root: place.root,
            proj: place.proj[..crossing].to_vec(),
            ty: ty.clone(),
        };
        let scoped = self.read_scoped(b).contains(&place.root);
        let local = self.temp_local(b, "receiver", ty.clone());
        if scoped {
            b.scoped_temps.insert(local);
        }
        stmts.push(ir::Stmt::Let(
            Pat::Bind(local),
            Expr {
                ty,
                kind: ExprKind::Read(handle, Use::Clone),
            },
        ));
        place.root = local;
        place.proj = place.proj[crossing..].to_vec();
        place
    }
}

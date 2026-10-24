//! Control flow that binds: `match` and `for`, and the patterns they bind
//! with, including when a scrutinee or collection may be borrowed rather
//! than copied.

use super::*;

impl Lower<'_> {
    // @ref LLP 0007#q3-parser-native--2026-10-23 — P47: propagate the failure, never unwrap it
    pub(super) fn try_(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        inner: &ast::Expr,
    ) -> R<Expr> {
        if self.tables.try_conversions.contains_key(&e.id) {
            return refuse(e.span, "an implicit error conversion in ?");
        }
        let value = self.expr(b, inner)?;
        let ret = b.ret.clone().ok_or_else(|| Unsupported {
            span: e.span,
            what: "? outside a native function".into(),
        })?;
        let (success, failure, error) = match (&value.ty, &ret) {
            (Ty::Option(_), Ty::Option(_)) => (1, 0, None),
            (Ty::Result(_, a), Ty::Result(_, c)) if a == c => (0, 1, Some((**a).clone())),
            _ => return refuse(e.span, "? with incompatible native return types"),
        };
        let found = self.temp_local(b, "try_value", ty.clone());
        let error = error.map(|t| self.temp_local(b, "try_error", t));
        let failure_value = Expr {
            ty: ret,
            kind: ExprKind::Variant(failure, error.map(|l| take(b, l)).into_iter().collect()),
        };
        Ok(Expr {
            ty,
            kind: ExprKind::Match(
                Box::new(value),
                vec![
                    ir::Arm {
                        pat: Pat::Variant(success, vec![Pat::Bind(found)]),
                        guard: None,
                        body: take(b, found),
                    },
                    ir::Arm {
                        pat: Pat::Variant(failure, error.map(Pat::Bind).into_iter().collect()),
                        guard: None,
                        body: Expr {
                            ty: Ty::Never,
                            kind: ExprKind::Return(Some(Box::new(failure_value))),
                        },
                    },
                ],
            ),
        })
    }

    /// Defs referenced anywhere under `node`, for the borrow decisions below.
    pub(super) fn mentions(
        &self,
        visit: impl FnOnce(&mut dyn FnMut(&ast::Expr)),
    ) -> BTreeSet<DefId> {
        let mut out = BTreeSet::new();
        visit(&mut |e: &ast::Expr| {
            if let E::Path(p) = &e.kind {
                for node in [p.id, e.id] {
                    if let Some(Res::Def(d) | Res::SelfValue(d)) = self.tables.res(node) {
                        out.insert(d);
                    }
                }
            }
        });
        out
    }

    pub(super) fn root_def(&self, b: &Body, place: &Place) -> Option<DefId> {
        b.by_def
            .iter()
            .find(|(_, l)| **l == place.root)
            .map(|(d, _)| *d)
    }

    pub(super) fn match_(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        scrutinee: &ast::Expr,
        arms: &[ast::Arm],
    ) -> R<Expr> {
        let place = self.place(b, scrutinee)?;
        // Matching a place by reference avoids copying it, which is only the
        // same as Pilot's read-then-match when no arm can touch that place.
        // Pilot reads the scrutinee; through an object handle another alias
        // could change it during an arm, so that read is a copy here too.
        let value = place
            .as_ref()
            .map(|p| self.read(b, p.clone(), scrutinee))
            .transpose()?;
        let consumes_binding = arms.iter().any(|arm| {
            let mut bindings = BTreeSet::new();
            pattern_defs(&arm.pat, self.tables, &mut bindings);
            let mut consumes = false;
            walk_arm(arm, &mut |e| {
                let (def, operands): (Option<DefId>, Vec<&ast::Expr>) = match &e.kind {
                    E::Call { callee, args } => {
                        let res = match &callee.kind { E::Path(p) => self.tables.res(p.id), _ => None };
                        (match res { Some(Res::Def(d)) => Some(d), _ => None }, args.iter().collect())
                    }
                    E::MethodCall { args, .. } => (self.tables.methods.get(&e.id).map(|m| m.fn_def), args.iter().collect()),
                    _ => (None, vec![]),
                };
                if let Some(sig) = def.and_then(|d| self.tables.fn_sigs.get(&d)) {
                    for (arg, (_, mode, _)) in operands.iter().zip(&sig.params) {
                        if *mode == ParamMode::Own {
                            consumes |= self.mentions(|f| walk(arg, f)).iter().any(|d| bindings.contains(d));
                        }
                    }
                }
                if self.tables.moves.contains(&e.id) {
                    if let E::Path(path) = &e.kind {
                        consumes |= matches!(self.tables.res(path.id).or_else(|| self.tables.res(e.id)),
                            Some(Res::Def(d)) if bindings.contains(&d));
                    }
                }
            });
            consumes
        });
        let borrow = !consumes_binding
            && place.as_ref().is_some_and(|p| {
                !p.ty.is_scalar()
                && !self.crosses(b, p)
                && !matches!(value.as_ref().unwrap().kind, ExprKind::Read(_, Use::Move))
                // @ref LLP 0007#q3-parser-native-performance--2026-10-23 — P50: an immutable value parameter stays put
                && ((b.locals[p.root].hold == Hold::Ref
                    && !self.holds_object(&b.locals[p.root].ty))
                    || self.root_def(b, p).is_some_and(|root| {
                        !self
                            .mentions(|f| arms.iter().for_each(|a| walk_arm(a, f)))
                            .contains(&root)
                    }))
            });
        let (scrutinee, hold) = match place {
            Some(place) if borrow => (
                Expr {
                    ty: place.ty.clone(),
                    kind: ExprKind::Borrow(place),
                },
                Hold::Ref,
            ),
            Some(_) => (value.unwrap(), Hold::Owned),
            None => (self.expr(b, scrutinee)?, Hold::Owned),
        };
        let mut lowered = vec![];
        for arm in arms {
            b.depth += 1;
            let first_binding = b.locals.len();
            let pat = self.pattern(b, &arm.pat, &scrutinee.ty.clone(), hold)?;
            let bindings = first_binding..b.locals.len();
            let guard = match &arm.guard {
                Some(g) => Some(self.expr(b, g)?),
                None => None,
            };
            let mut body = self.expr(b, &arm.body)?;
            if hold == Hold::Owned {
                // @ref LLP 0007#build-7-author-frictions--2026-10-24 — P64: these bindings are fresh on every match, even inside a loop
                let mut block = ir::Block {
                    stmts: vec![],
                    tail: Some(Box::new(body)),
                };
                access::consume_dead_buffers(&b.locals, &mut block, |root| {
                    bindings.contains(&root)
                });
                body = *block.tail.unwrap();
            }
            if ty == Ty::Unit && !matches!(body.ty, Ty::Unit | Ty::Never) {
                body = Expr {
                    ty: Ty::Unit,
                    kind: ExprKind::Block(ir::Block {
                        stmts: vec![ir::Stmt::Expr(body)],
                        tail: None,
                    }),
                };
            }
            lowered.push(ir::Arm { pat, guard, body });
            b.depth -= 1;
        }
        let _ = e;
        Ok(Expr {
            ty,
            kind: ExprKind::Match(Box::new(scrutinee), lowered),
        })
    }

    pub(super) fn for_(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        label: &Option<ast::Ident>,
        pat: &ast::Pattern,
        iter: &ast::Expr,
        spec: &ast::LoopSpec,
        body: &ast::Block,
    ) -> R<Expr> {
        let label = label.as_ref().map(|l| l.name.clone());
        if let E::Range { lo, hi, inclusive } = &iter.kind {
            let lo = self.expr(b, lo)?;
            let hi = self.expr(b, hi)?;
            let PatternKind::Binding { name, sub: None } = &pat.kind else {
                return refuse(pat.span, "a pattern over an integer range");
            };
            let Some(Res::Def(def)) = self.tables.res(pat.id).or_else(|| self.tables.res(name.id))
            else {
                return refuse(pat.span, "an unresolved loop binding");
            };
            b.depth += 1;
            let local = bind(b, def, &name.name, lo.ty.clone(), Hold::Owned);
            let (init, body) = self.spec_body(b, &label, spec, body)?;
            b.depth -= 1;
            let loop_ = Expr {
                ty: Ty::Unit,
                kind: ExprKind::ForRange(
                    label,
                    local,
                    Box::new(lo),
                    Box::new(hi),
                    *inclusive,
                    body,
                ),
            };
            return Ok(self.spec_wrap(init, loop_));
        }
        let mut guard = None;
        let source = match self.place(b, iter)? {
            // Pilot iterates a copy of a collection inside an object, under an
            // iteration reservation that traps structural writes through any
            // alias (`E_ITER_INVALIDATED`).
            Some(place) if self.crosses(b, &place) => {
                let steps = self.program.steps(&b.locals[place.root].ty, &place);
                let at = self
                    .program
                    .crossing(&b.locals[place.root].ty, &place)
                    .unwrap();
                if !place.proj.iter().all(|p| match p {
                    Proj::Index(i) => {
                        matches!(i.kind, ExprKind::Int(_) | ExprKind::Read(_, Use::Copy))
                    }
                    Proj::TupleField(_) => true,
                }) {
                    return refuse(
                        iter.span,
                        "iterating an object's collection at a computed index",
                    );
                }
                let handle = Place {
                    root: place.root,
                    proj: place.proj[..at].to_vec(),
                    ty: steps[at].clone(),
                };
                guard = Some((handle, place.proj[at..].to_vec()));
                (self.read(b, place, iter)?, true)
            }
            Some(place) => {
                let root = self.root_def(b, &place);
                if root.is_some_and(|r| {
                    self.mentions(|f| {
                        walk_block(body, f);
                        for e in spec.invariants.iter().chain(spec.decreases.as_deref()) {
                            walk(e, f);
                        }
                    })
                    .contains(&r)
                }) {
                    return refuse(
                        iter.span,
                        "a loop body that touches the collection it iterates",
                    );
                }
                let inner = Expr {
                    ty: place.ty.clone(),
                    kind: ExprKind::Borrow(place),
                };
                (self.view_of_ref(inner, iter.span)?, false)
            }
            None => (self.expr(b, iter)?, true),
        };
        let (view, owned) = source;
        let owned = owned && !matches!(view.ty, Ty::View(_));
        let elem = match &view.ty {
            Ty::List(t) | Ty::View(t) => (**t).clone(),
            Ty::Bytes => Ty::Int(laser_sema::types::IntKind::U8),
            _ => return refuse(iter.span, "iterating this type"),
        };
        let hold = if owned { Hold::Owned } else { Hold::Ref };
        b.depth += 1;
        let pat = self.pattern(b, pat, &elem, hold)?;
        let (init, body) = self.spec_body(b, &label, spec, body)?;
        b.depth -= 1;
        let _ = e;
        let each = Expr {
            ty: Ty::Unit,
            kind: ExprKind::ForEach(label, pat, Box::new(view), owned, body),
        };
        let each = self.spec_wrap(init, each);
        Ok(match guard {
            Some((handle, path)) => Expr {
                ty: Ty::Unit,
                kind: ExprKind::Guard(ir::Resv::Iteration, handle, path, Box::new(each)),
            },
            None => each,
        })
    }

    fn view_of_ref(&self, inner: Expr, span: Span) -> R<Expr> {
        Ok(match inner.ty.clone() {
            Ty::View(_) => match inner.kind {
                ExprKind::Borrow(place) => Expr {
                    ty: place.ty.clone(),
                    kind: ExprKind::Read(place, Use::Copy),
                },
                _ => inner,
            },
            Ty::Bytes => Expr {
                ty: Ty::View(Box::new(Ty::Int(laser_sema::types::IntKind::U8))),
                kind: ExprKind::ViewOf(Box::new(inner)),
            },
            Ty::List(elem) => Expr {
                ty: Ty::View(elem),
                kind: ExprKind::ViewOf(Box::new(inner)),
            },
            _ => return refuse(span, "iterating this type"),
        })
    }

    pub(super) fn pattern(
        &mut self,
        b: &mut Body,
        p: &ast::Pattern,
        ty: &Ty,
        hold: Hold,
    ) -> R<Pat> {
        Ok(match &p.kind {
            PatternKind::Wild => Pat::Wild,
            PatternKind::Binding { name, sub: None } => {
                let Some(Res::Def(def)) =
                    self.tables.res(p.id).or_else(|| self.tables.res(name.id))
                else {
                    return refuse(p.span, "an unresolved binding");
                };
                Pat::Bind(bind(b, def, &name.name, ty.clone(), hold))
            }
            PatternKind::Lit(ast::Lit::Int(n)) => Pat::Int(*n as i128),
            PatternKind::Lit(ast::Lit::Bool(v)) => Pat::Bool(*v),
            PatternKind::Lit(ast::Lit::Str(s)) => Pat::Str(s.clone()),
            PatternKind::NegativeInt(n) => Pat::Int(-(*n as i128)),
            PatternKind::Range { lo, hi, inclusive } => Pat::Range(*lo, *hi, *inclusive),
            PatternKind::Tuple(ps) => {
                let Ty::Tuple(ts) = ty else {
                    return refuse(p.span, "a tuple pattern on a non-tuple");
                };
                Pat::Tuple(
                    ps.iter()
                        .zip(ts)
                        .map(|(p, t)| self.pattern(b, p, t, hold))
                        .collect::<R<Vec<_>>>()?,
                )
            }
            PatternKind::Path(path) | PatternKind::TupleStruct { path, .. } => {
                let def = match self.tables.res(path.id).or_else(|| self.tables.res(p.id)) {
                    Some(Res::Def(d)) if self.tables.def(d).kind == DefKind::Variant => d,
                    _ => return refuse(p.span, "a constant pattern"),
                };
                let index = self.variant_index(def, p.span)?;
                let payload = self.payload(ty, index, p.span)?;
                let fields = match &p.kind {
                    PatternKind::TupleStruct { fields, .. } => fields.as_slice(),
                    _ => &[],
                };
                self.indirect_patterns(ty, &payload, fields.iter())?;
                Pat::Variant(
                    index,
                    fields
                        .iter()
                        .zip(&payload)
                        .map(|(p, t)| self.pattern(b, p, t, hold))
                        .collect::<R<Vec<_>>>()?,
                )
            }
            PatternKind::Record { .. } if matches!(ty, Ty::Object(_)) => {
                return refuse(p.span, "a record pattern on an object handle");
            }
            PatternKind::Record { path, fields, .. } => {
                let def = match path {
                    Some(path) => {
                        match self.tables.res(path.id).or_else(|| self.tables.res(p.id)) {
                            Some(Res::Def(d)) => Some(d),
                            _ => return refuse(p.span, "an unresolved record pattern"),
                        }
                    }
                    None => None,
                };
                let variant = match def {
                    Some(d) if self.tables.def(d).kind == DefKind::Variant => {
                        Some((d, self.variant_index(d, p.span)?))
                    }
                    _ => None,
                };
                let (names, tys): (Vec<String>, Vec<Ty>) = match variant {
                    Some((d, v)) => (
                        self.tables
                            .fields
                            .get(&d)
                            .into_iter()
                            .flatten()
                            .map(|(n, _)| n.clone())
                            .collect(),
                        self.payload(ty, v, p.span)?,
                    ),
                    None => match ty {
                        Ty::Record(r) | Ty::Object(r) => {
                            self.program.records[*r].fields.iter().cloned().unzip()
                        }
                        _ => return refuse(p.span, "a record pattern on this type"),
                    },
                };
                let mut pats = vec![Pat::Wild; names.len()];
                for f in fields {
                    let Some(pos) = names.iter().position(|n| *n == f.name.name) else {
                        return refuse(f.span, format!("the field {}", f.name.name));
                    };
                    let sub = match &f.pat {
                        Some(sub) => {
                            self.indirect_patterns(ty, &tys[pos..=pos], std::iter::once(sub))?;
                            self.pattern(b, sub, &tys[pos], hold)?
                        }
                        None => self.pattern(
                            b,
                            &ast::Pattern {
                                id: f.id,
                                span: f.span,
                                kind: PatternKind::Binding {
                                    name: f.name.clone(),
                                    sub: None,
                                },
                            },
                            &tys[pos],
                            hold,
                        )?,
                    };
                    pats[pos] = sub;
                }
                match variant {
                    Some((_, v)) => Pat::Variant(v, pats),
                    None => Pat::Tuple(pats),
                }
            }
            _ => return refuse(p.span, "this pattern"),
        })
    }

    pub(super) fn payload(&self, ty: &Ty, variant: usize, span: Span) -> R<Vec<Ty>> {
        Ok(match (ty, variant) {
            (Ty::Option(_), 0) => vec![],
            (Ty::Option(t), 1) => vec![(**t).clone()],
            (Ty::Result(t, _), 0) => vec![(**t).clone()],
            (Ty::Result(_, e), 1) => vec![(**e).clone()],
            (Ty::Enum(i), v) => self.program.enums[*i].variants[v].1.clone(),
            _ => return refuse(span, "a variant pattern on this type"),
        })
    }

    fn indirect_patterns<'a>(
        &self,
        owner: &Ty,
        payload: &[Ty],
        patterns: impl Iterator<Item = &'a ast::Pattern>,
    ) -> R<()> {
        for (ty, p) in payload.iter().zip(patterns) {
            if self.program.indirect(owner, ty)
                && !matches!(
                    p.kind,
                    PatternKind::Wild | PatternKind::Binding { sub: None, .. }
                )
            {
                return refuse(
                    p.span,
                    "a nested pattern through a recursive enum payload (bind it first)",
                );
            }
        }
        Ok(())
    }
}

// @ref LLP 0007#build-7-author-frictions--2026-10-24 — P64 preserves owned pattern bindings
fn pattern_defs(pat: &ast::Pattern, tables: &Tables, out: &mut BTreeSet<DefId>) {
    if let Some(Res::Def(d)) = tables.res(pat.id) {
        out.insert(d);
    }
    match &pat.kind {
        PatternKind::Binding { name, sub } => {
            if let Some(Res::Def(d)) = tables.res(name.id) {
                out.insert(d);
            }
            if let Some(p) = sub {
                pattern_defs(p, tables, out);
            }
        }
        PatternKind::Tuple(ps) | PatternKind::TupleStruct { fields: ps, .. } => {
            for p in ps {
                pattern_defs(p, tables, out);
            }
        }
        PatternKind::Record { fields, .. } => {
            for field in fields {
                if let Some(p) = &field.pat {
                    pattern_defs(p, tables, out);
                } else if let Some(Res::Def(d)) = tables.res(field.id) {
                    out.insert(d);
                }
            }
        }
        _ => {}
    }
}

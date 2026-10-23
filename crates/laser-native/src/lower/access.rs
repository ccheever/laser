//! The access discipline: which places an argument holds while later
//! arguments evaluate, which accesses cross object handles and so meet
//! Pilot's run-time reservations, and which bindings are read-scoped.

use super::*;

impl Lower<'_> {
    /// Locals sema marks as `read` bindings whose values hold objects.
    pub(super) fn read_scoped(&self, body: &Body) -> Vec<LocalId> {
        let mut out: Vec<_> = body
            .by_def
            .iter()
            .filter(|(d, l)| {
                self.tables.read_bindings.contains(d) && self.holds_object(&body.locals[**l].ty)
            })
            .map(|(_, l)| *l)
            .collect();
        out.sort_unstable();
        out
    }

    fn holds_object(&self, t: &Ty) -> bool {
        fn visit(cx: &Lower<'_>, t: &Ty, seen: &mut std::collections::HashSet<Ty>) -> bool {
            if !seen.insert(t.clone()) {
                return false;
            }
            match t {
                Ty::Object(_) => true,
                Ty::List(t) | Ty::View(t) | Ty::Option(t) => visit(cx, t, seen),
                Ty::Result(a, b) => visit(cx, a, seen) || visit(cx, b, seen),
                Ty::Tuple(ts) => ts.iter().any(|t| visit(cx, t, seen)),
                Ty::Record(r) => cx.program.records[*r]
                    .fields
                    .iter()
                    .any(|(_, t)| visit(cx, t, seen)),
                Ty::Enum(i) => cx.program.enums[*i]
                    .variants
                    .iter()
                    .any(|(_, ts)| ts.iter().any(|t| visit(cx, t, seen))),
                _ => false,
            }
        }
        // Recursive value enums (notably JSON) form a type graph, not a tree.
        visit(self, t, &mut std::collections::HashSet::new())
    }

    /// A read binding's scope covers what it reaches; Pilot extends that
    /// scope into callees through the argument, which the native scope (one
    /// per function) cannot follow, so such calls are refused.
    pub(super) fn refuse_read_scoped(&self, b: &Body, e: &ast::Expr) -> R<()> {
        if !self
            .node_ty(e.id, e.span)
            .is_ok_and(|t| self.holds_object(&t))
        {
            return Ok(());
        }
        let mut found = false;
        walk(e, &mut |x| {
            if let E::Path(p) = &x.kind {
                for node in [p.id, x.id] {
                    if let Some(Res::Def(d) | Res::SelfValue(d)) = self.tables.res(node) {
                        if self.tables.read_bindings.contains(&d)
                            && b.by_def
                                .get(&d)
                                .is_some_and(|l| self.holds_object(&b.locals[*l].ty))
                        {
                            found = true;
                        }
                    }
                }
            }
        });
        if found {
            return refuse(
                e.span,
                "passing a read binding that holds objects to a call",
            );
        }
        Ok(())
    }

    /// Whether the place reaches through an object handle, so accesses to
    /// it are checked against reservations and others may alias it.
    pub(super) fn crosses(&self, b: &Body, place: &Place) -> bool {
        self.program
            .crossing(&b.locals[place.root].ty, place)
            .is_some()
    }

    pub(super) fn receiver_name(&self, b: &Body, place: &Place) -> String {
        let mut name = b.locals[place.root].name.clone();
        for (proj, base) in place
            .proj
            .iter()
            .zip(self.program.steps(&b.locals[place.root].ty, place))
        {
            match proj {
                Proj::Index(i) => name.push_str(&match i.kind {
                    ExprKind::Int(n) => format!("[{n}]"),
                    _ => "[?]".into(),
                }),
                Proj::TupleField(n) => {
                    let field = match base {
                        Ty::Object(r) | Ty::Record(r) => {
                            self.program.records[r].fields[*n].0.clone()
                        }
                        _ => n.to_string(),
                    };
                    name.push_str(&format!(".{field}"));
                }
            }
        }
        name
    }

    /// A reservation inside the last object does not keep its ancestors
    /// alive. Single crossings are stable while their owning value stays
    /// put (checked below); nested handles and effectful projections need
    /// an owned handle snapshot. Nested indexed bases would also form Rust
    /// references before the final reservation check.
    pub(super) fn stable_receiver(&self, b: &Body, place: &Place, span: Span) -> R<()> {
        let crossings = self
            .program
            .steps(&b.locals[place.root].ty, place)
            .iter()
            .filter(|t| matches!(t, Ty::Object(_)))
            .count();
        if crossings > 1 {
            return refuse(
                span,
                format!(
                    "receiver `{}` through nested object handles",
                    self.receiver_name(b, place)
                ),
            );
        }
        if crossings > 0
            && (place
                .proj
                .iter()
                .filter(|p| matches!(p, Proj::Index(_)))
                .count()
                > 1
                || place
                    .proj
                    .iter()
                    .any(|p| matches!(p, Proj::Index(i) if !pure_index(i))))
        {
            return refuse(
                span,
                format!(
                    "receiver `{}` with complex indexing across an object handle",
                    self.receiver_name(b, place)
                ),
            );
        }
        Ok(())
    }

    /// A read of a place, unless an earlier argument holds it exclusively.
    pub(super) fn read_place(&self, b: &Body, place: Place, e: &ast::Expr) -> R<Expr> {
        self.stable_receiver(b, &place, e.span)?;
        let conflict = self.conflict(b, &place, false, e.span)?;
        Ok(conflicted(conflict, self.read(b, place, e.id)))
    }

    /// Whether an access to `place` meets a place an earlier argument of an
    /// enclosing call holds: a read conflicts with an `inout` argument, a
    /// write with any held argument. Indices that only run time can compare
    /// are refused.
    pub(super) fn conflict(
        &self,
        b: &Body,
        place: &Place,
        write: bool,
        span: Span,
    ) -> R<Option<(&'static str, &'static str)>> {
        let path = steps(place);
        for (receiver, kind) in &self.held {
            if receiver.root != place.root || (!write && *kind != ir::Resv::Exclusive) {
                continue;
            }
            let held = steps(receiver);
            let mut overlap = true;
            for (a, c) in held.iter().zip(&path) {
                match (a, c) {
                    (Step::Field(x), Step::Field(y)) if x != y => overlap = false,
                    (Step::Index(Some(x)), Step::Index(Some(y))) if x != y => overlap = false,
                    (Step::Index(None), Step::Index(_)) | (Step::Index(_), Step::Index(None)) => {
                        return refuse(
                            span,
                            format!(
                                "an access that may overlap receiver `{}` at a computed index",
                                self.receiver_name(b, receiver)
                            ),
                        );
                    }
                    _ => {}
                }
                if !overlap {
                    break;
                }
            }
            if !overlap {
                // Rust cannot split borrows through Vec indexing, even at
                // constant indices that Pilot knows are disjoint.
                if write && held.iter().any(|p| matches!(p, Step::Index(_))) {
                    return refuse(
                        span,
                        format!(
                            "a write beside indexed receiver `{}`",
                            self.receiver_name(b, receiver)
                        ),
                    );
                }
                continue;
            }
            if let Some(crossing) = self.program.crossing(&b.locals[receiver.root].ty, receiver) {
                if write && path.len() <= crossing {
                    return refuse(
                        span,
                        format!(
                            "a write to an ancestor of receiver `{}` across an object handle",
                            self.receiver_name(b, receiver)
                        ),
                    );
                }
                // The paths inside objects are checked dynamically, including
                // aliases with different source roots.
                continue;
            }
            if self.crosses(b, place) {
                return refuse(
                    span,
                    format!(
                        "an access through an object handle beneath receiver `{}`",
                        self.receiver_name(b, receiver)
                    ),
                );
            }
            if *kind == ir::Resv::Exclusive
                && path.iter().filter(|p| matches!(p, Step::Index(_))).count() > 1
            {
                return refuse(
                    span,
                    format!(
                        "nested indexing beneath exclusive receiver `{}`",
                        self.receiver_name(b, receiver)
                    ),
                );
            }
            return Ok(Some(if write {
                ("E_ACCESS_CONFLICT", "write conflicts with an active view")
            } else {
                ("E_ACCESS_CONFLICT", "read conflicts with an exclusive view")
            }));
        }
        Ok(None)
    }

    /// Records what argument `arg` of a call holds for the arguments after it.
    pub(super) fn hold(&mut self, arg: &Expr, e: &ast::Expr) {
        let arg = match &arg.kind {
            ExprKind::Reserved(_, inner) | ExprKind::ViewOf(inner) => inner,
            _ => arg,
        };
        let (kind, place) = match &arg.kind {
            ExprKind::BorrowMut(p) => (ir::Resv::Exclusive, p),
            ExprKind::Borrow(p)
                if !self
                    .tables
                    .ty(e.id)
                    .is_some_and(|t| laser_sema::is_copyable(self.tables, t)) =>
            {
                (ir::Resv::Read, p)
            }
            _ => return,
        };
        self.held.push((place.clone(), kind));
    }
}

// @ref LLP 0007#q3-parser-native--2026-10-23 — P49: an index cannot invalidate its base
fn pure_index(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Int(_) => true,
        ExprKind::Read(p, Use::Copy) | ExprKind::Borrow(p) => p.proj.iter().all(|p| match p {
            Proj::TupleField(_) => true,
            Proj::Index(i) => pure_index(i),
        }),
        ExprKind::Arith(_, _, a, c) => pure_index(a) && pure_index(c),
        ExprKind::Reserved(ir::Resv::Read, inner) => pure_index(inner),
        ExprKind::Builtin(Builtin::Len, args) => args.iter().all(pure_index),
        _ => false,
    }
}

/// A step of a place's path, as far as lowering can know it.
#[derive(Clone, Debug)]
pub(super) enum Step {
    Field(usize),
    /// A constant index, or `None` for one only run time knows.
    Index(Option<i128>),
}

pub(super) fn steps(place: &Place) -> Vec<Step> {
    place
        .proj
        .iter()
        .map(|p| match p {
            Proj::TupleField(n) => Step::Field(*n),
            Proj::Index(i) => Step::Index(match i.kind {
                ExprKind::Int(v) => Some(v),
                _ => None,
            }),
        })
        .collect()
}

/// The access, or the trap Pilot raises instead of making it.
pub(super) fn conflicted(conflict: Option<(&'static str, &'static str)>, access: Expr) -> Expr {
    match conflict {
        Some((code, message)) => Expr {
            ty: access.ty.clone(),
            kind: ExprKind::Trapped(code, message, Box::new(access)),
        },
        None => access,
    }
}

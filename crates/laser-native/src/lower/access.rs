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
        match t {
            Ty::Object(_) => true,
            Ty::List(t) | Ty::View(t) | Ty::Option(t) => self.holds_object(t),
            Ty::Result(a, b) => self.holds_object(a) || self.holds_object(b),
            Ty::Tuple(ts) => ts.iter().any(|t| self.holds_object(t)),
            Ty::Record(r) => self.program.records[*r]
                .fields
                .iter()
                .any(|(_, t)| self.holds_object(t)),
            Ty::Enum(i) => self.program.enums[*i]
                .variants
                .iter()
                .any(|(_, ts)| ts.iter().any(|t| self.holds_object(t))),
            _ => false,
        }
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

    /// A read of a place, unless an earlier argument holds it exclusively.
    pub(super) fn read_place(&self, b: &Body, place: Place, e: &ast::Expr) -> R<Expr> {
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
        if self.crosses(b, place) {
            return Ok(None);
        }
        let path = steps(place);
        for (root, held, kind) in &self.held {
            if *root != place.root || (!write && *kind != ir::Resv::Exclusive) {
                continue;
            }
            let mut overlap = true;
            for (a, c) in held.iter().zip(&path) {
                match (a, c) {
                    (Step::Field(x), Step::Field(y)) if x != y => overlap = false,
                    (Step::Index(Some(x)), Step::Index(Some(y))) if x != y => overlap = false,
                    (Step::Index(None), Step::Index(_)) | (Step::Index(_), Step::Index(None)) => {
                        return refuse(
                            span,
                            "an access that may overlap an earlier argument at a computed index",
                        );
                    }
                    _ => {}
                }
                if !overlap {
                    break;
                }
            }
            if overlap && place.proj.iter().any(|p| matches!(p, Proj::Index(i) if !matches!(i.kind, ExprKind::Int(_) | ExprKind::Read(_, Use::Copy)))) {
                return refuse(span, "a conflicting access with a computed index");
            }
            if overlap {
                return Ok(Some(if write {
                    ("E_ACCESS_CONFLICT", "write conflicts with an active view")
                } else {
                    ("E_ACCESS_CONFLICT", "read conflicts with an exclusive view")
                }));
            }
        }
        Ok(None)
    }

    /// Records what argument `arg` of a call holds for the arguments after it.
    pub(super) fn hold(&mut self, b: &Body, arg: &Expr, e: &ast::Expr) {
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
        if !self.crosses(b, place) {
            self.held.push((place.root, steps(place), kind));
        }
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

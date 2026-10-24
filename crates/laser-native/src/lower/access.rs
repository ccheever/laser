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
        out.extend(&body.scoped_temps);
        out.sort_unstable();
        out
    }

    pub(super) fn holds_object(&self, t: &Ty) -> bool {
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
        Ok(conflicted(conflict, self.read(b, place, e)?))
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

// @ref LLP 0007#build-7-author-frictions--2026-10-24 — P64: dead owned buffers transfer; call loans end after the call
pub(super) fn buffer_value(ty: &Ty) -> bool {
    matches!(ty, Ty::Str | Ty::Bytes | Ty::Option(_) | Ty::Result(_, _))
        || *ty == Ty::List(Box::new(Ty::Int(IntKind::U8)))
}

pub(super) fn consume_dead_values(
    locals: &mut [Local],
    body: &mut ir::Block,
    eligible: &dyn Fn(LocalId) -> bool,
) {
    let mut last = HashMap::new();
    let mut borrowed = BTreeSet::new();
    let mut position = 0;
    byte_list_block(body, false, &mut |e, _, mutation| {
        position += 1;
        match &e.kind {
            ExprKind::Read(p, _) | ExprKind::Borrow(p) | ExprKind::BorrowMut(p) => {
                last.insert(p.root, position);
                // A view or another function could retain a reference. Only
                // these builtins' mutable arguments are known not to do so.
                if matches!(e.kind, ExprKind::BorrowMut(_)) && !mutation {
                    borrowed.insert(p.root);
                }
            }
            ExprKind::ViewOf(value) => {
                if let Some(root) = loan_root(value) {
                    borrowed.insert(root);
                }
            }
            ExprKind::Call(_, args) if contains_view(&e.ty) => {
                for arg in args {
                    if let Some(root) = loan_root(arg) {
                        borrowed.insert(root);
                    }
                }
            }
            ExprKind::Match(subject, arms) => {
                if let Some(root) = loan_root(subject) {
                    let mut bindings = BTreeSet::new();
                    for arm in arms {
                        pattern_locals(&arm.pat, &mut bindings);
                    }
                    if contains_view(&e.ty) || bindings.iter().any(|l| borrowed.contains(l)) {
                        borrowed.insert(root);
                    }
                }
            }
            _ => {}
        }
    });
    position = 0;
    byte_list_block(body, false, &mut |e, candidate, _| {
        position += 1;
        // A borrowed subject can become owned only after last-access analysis
        // proves this very read is a move. Live subjects keep borrowed arms,
        // so consuming one field cannot clone unrelated fields.
        if let ExprKind::Match(subject, arms) = &mut e.kind {
            if let ExprKind::Borrow(p) = &subject.kind {
                if candidate
                    && eligible(p.root)
                    && p.proj.is_empty()
                    && locals[p.root].hold == Hold::Owned
                    && last.get(&p.root).is_some_and(|last| *last <= position)
                    && !borrowed.contains(&p.root)
                {
                    subject.kind = ExprKind::Read(p.clone(), Use::Move);
                    for arm in arms {
                        let mut bindings = BTreeSet::new();
                        pattern_locals(&arm.pat, &mut bindings);
                        for local in &bindings {
                            locals[*local].hold = Hold::Owned;
                        }
                        let body = std::mem::replace(
                            &mut arm.body,
                            Expr {
                                ty: Ty::Unit,
                                kind: ExprKind::Unit,
                            },
                        );
                        let mut block = ir::Block {
                            stmts: vec![],
                            tail: Some(Box::new(body)),
                        };
                        consume_dead_values(locals, &mut block, &|root| bindings.contains(&root));
                        arm.body = *block.tail.unwrap();
                    }
                }
            }
        }
        if let ExprKind::Read(p, use_ @ Use::Clone) = &mut e.kind {
            if candidate
                && eligible(p.root)
                && p.proj.is_empty()
                && locals[p.root].hold == Hold::Owned
                && !p.ty.is_scalar()
                && last.get(&p.root) == Some(&position)
                && !borrowed.contains(&p.root)
            {
                *use_ = Use::Move;
            }
        }
    });
}

fn pattern_locals(pat: &Pat, out: &mut BTreeSet<LocalId>) {
    match pat {
        Pat::Bind(local) => {
            out.insert(*local);
        }
        Pat::Tuple(parts) | Pat::Variant(_, parts) => {
            for part in parts {
                pattern_locals(part, out);
            }
        }
        _ => {}
    }
}

pub(super) fn has_reservations(p: &mut ir::Program) -> bool {
    let mut found = p.functions.iter().any(|f| !f.read_scoped.is_empty());
    let mut visit = |e: &mut Expr, _: bool, _: bool| {
        found |= matches!(e.kind, ExprKind::Reserved(..) | ExprKind::Guard(..));
    };
    for f in &mut p.functions {
        byte_list_block(&mut f.body, false, &mut visit);
    }
    for t in &mut p.tests {
        byte_list_block(&mut t.body, false, &mut visit);
    }
    found
}

/// Visit accesses in evaluation order. Candidates inside a repeating region
/// stay copies, including a textual last access repeated on the next iteration.
fn byte_list_block(b: &mut ir::Block, repeat: bool, f: &mut impl FnMut(&mut Expr, bool, bool)) {
    for stmt in &mut b.stmts {
        match stmt {
            ir::Stmt::Let(_, e) | ir::Stmt::Expr(e) | ir::Stmt::Assert(e) => {
                byte_list_expr(e, repeat, false, false, f)
            }
            ir::Stmt::Assign(p, e, _) => {
                byte_list_indices(p, repeat, f);
                byte_list_expr(e, repeat, false, false, f);
                // A store occurs after its RHS and keeps the old storage live
                // through that RHS. This synthetic access is never emitted.
                f(
                    &mut Expr {
                        ty: p.ty.clone(),
                        kind: ExprKind::Read(p.clone(), Use::Copy),
                    },
                    false,
                    false,
                );
            }
        }
    }
    if let Some(e) = &mut b.tail {
        byte_list_expr(e, repeat, false, false, f);
    }
}

fn byte_list_indices(p: &mut Place, repeat: bool, f: &mut impl FnMut(&mut Expr, bool, bool)) {
    for proj in &mut p.proj {
        if let Proj::Index(e) = proj {
            byte_list_expr(e, repeat, false, false, f);
        }
    }
}

fn byte_list_expr(
    e: &mut Expr,
    repeat: bool,
    candidate: bool,
    mutation: bool,
    f: &mut impl FnMut(&mut Expr, bool, bool),
) {
    match &mut e.kind {
        ExprKind::Read(p, _) | ExprKind::Borrow(p) | ExprKind::BorrowMut(p) => {
            byte_list_indices(p, repeat, f)
        }
        ExprKind::Builtin(op, args) => {
            let consume = matches!(op, Builtin::BytesFromList | Builtin::StrFromUtf8) && !repeat;
            let write = matches!(
                op,
                Builtin::ListPush | Builtin::ListExtend | Builtin::ByteExtend | Builtin::JsonPrint
            );
            for arg in args {
                byte_list_expr(arg, repeat, consume, write, f);
            }
        }
        ExprKind::Call(_, args)
        | ExprKind::Variant(_, args)
        | ExprKind::Tuple(args)
        | ExprKind::List(args) => {
            for arg in args {
                byte_list_expr(arg, repeat, false, false, f);
            }
        }
        ExprKind::Arith(_, _, a, b)
        | ExprKind::FloatArith(_, a, b)
        | ExprKind::Compare(_, a, b)
        | ExprKind::And(a, b)
        | ExprKind::Or(a, b) => {
            byte_list_expr(a, repeat, false, false, f);
            byte_list_expr(b, repeat, false, false, f);
        }
        ExprKind::BorrowTemp(a)
        | ExprKind::ViewOf(a)
        | ExprKind::FloatNeg(a)
        | ExprKind::FloatCast(a)
        | ExprKind::Not(a)
        | ExprKind::Neg(_, a)
        | ExprKind::Cast(_, a) => byte_list_expr(a, repeat, false, false, f),
        ExprKind::Reserved(_, a) | ExprKind::Trapped(_, _, a) => {
            byte_list_expr(a, repeat, candidate, mutation, f)
        }
        ExprKind::If(c, a, b) => {
            byte_list_expr(c, repeat, false, false, f);
            byte_list_block(a, repeat, f);
            if let Some(b) = b {
                byte_list_block(b, repeat, f);
            }
        }
        ExprKind::Match(s, arms) => {
            byte_list_expr(s, repeat, false, false, f);
            for arm in arms {
                if let Some(g) = &mut arm.guard {
                    byte_list_expr(g, true, false, false, f);
                }
                byte_list_expr(&mut arm.body, repeat, false, false, f);
            }
        }
        ExprKind::Block(b) => byte_list_block(b, repeat, f),
        ExprKind::While(_, c, b) => {
            byte_list_expr(c, true, false, false, f);
            byte_list_block(b, true, f);
        }
        ExprKind::Loop(_, b) => byte_list_block(b, true, f),
        ExprKind::ForRange(_, _, a, b, _, body) => {
            byte_list_expr(a, repeat, false, false, f);
            byte_list_expr(b, repeat, false, false, f);
            byte_list_block(body, true, f);
        }
        ExprKind::ForEach(_, _, xs, _, body) => {
            byte_list_expr(xs, repeat, false, false, f);
            byte_list_block(body, true, f);
        }
        ExprKind::Guard(_, handle, path, inner) => {
            byte_list_indices(handle, repeat, f);
            for proj in path {
                if let Proj::Index(i) = proj {
                    byte_list_expr(i, repeat, false, false, f);
                }
            }
            f(
                &mut Expr {
                    ty: handle.ty.clone(),
                    kind: ExprKind::Borrow(handle.clone()),
                },
                false,
                false,
            );
            byte_list_expr(inner, repeat, false, false, f);
        }
        ExprKind::Return(Some(a)) => byte_list_expr(a, repeat, false, false, f),
        ExprKind::Int(_)
        | ExprKind::Float(_)
        | ExprKind::Bool(_)
        | ExprKind::Str(_)
        | ExprKind::Bytes(_)
        | ExprKind::Unit
        | ExprKind::Return(None)
        | ExprKind::Break(_)
        | ExprKind::Continue(_)
        | ExprKind::Trap(_, _) => {}
    }
    f(e, candidate || !repeat, mutation);
    // Arguments borrow until invocation completes, even if a later argument
    // would otherwise be the last access. Earlier completed calls do not keep
    // a buffer alive. Views are separately fenced for their entire function.
    if let ExprKind::Call(_, args) | ExprKind::Builtin(_, args) = &e.kind {
        for arg in args {
            let mut inner = arg;
            while let ExprKind::Reserved(_, e) | ExprKind::Trapped(_, _, e) = &inner.kind {
                inner = e;
            }
            if let ExprKind::Borrow(p) | ExprKind::BorrowMut(p) = &inner.kind {
                f(
                    &mut Expr {
                        ty: p.ty.clone(),
                        kind: ExprKind::Read(p.clone(), Use::Copy),
                    },
                    false,
                    false,
                );
            }
        }
    }
}

fn loan_root(e: &Expr) -> Option<LocalId> {
    match &e.kind {
        ExprKind::Borrow(p) | ExprKind::BorrowMut(p) => Some(p.root),
        ExprKind::Reserved(_, e) | ExprKind::Trapped(_, _, e) => loan_root(e),
        _ => None,
    }
}

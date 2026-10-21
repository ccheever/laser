//! Checker rules introduced by the second language-spec iteration.
use super::Checker;
use crate::{infer::substitute, tables::*, types::*};
use laser_core::{Rewrite, RewriteEdit, Span};
use laser_syntax::ast::*;
use std::collections::HashSet;

impl Checker<'_> {
    // @ref LLP 0001.002#5-expressions-and-statements — ignoring fallibility is explicit
    pub fn discard_result(&mut self, ty: &Ty, span: Span) {
        let ty = self.infer.resolve(ty);
        if matches!(self.adt_name(&ty), Some("Result" | "Option")) {
            self.error(
                "E_RESULT_DISCARDED",
                span,
                "discarded Result or Option; handle it or write let _ = …",
            );
            if let Some(diag) = self.diags.items.last_mut() {
                diag.rewrite = Some(Rewrite {
                    edits: vec![RewriteEdit {
                        span: Span::new(span.file, span.start, span.start),
                        text: "let _ = ".into(),
                    }],
                    explains: "wrap the discarded expression in let _ = …".into(),
                });
            }
        }
    }

    pub fn divergence_hint(&mut self, code: &str, span: Span, message: &str) {
        let id = match code {
            "E_RESULT_DISCARDED" => Some("D029"),
            "E_RESOURCE_UNCLOSED" => Some("D028"),
            "E_UNRESOLVED_NAME" => match message.strip_prefix("unresolved name ") {
                Some("Vec") => Some("D020"),
                Some("String" | "str") => Some("D021"),
                Some("usize") => Some("D022"),
                Some("Rc" | "Arc") => Some("D024"),
                Some("println") => Some("D008"),
                _ => None,
            },
            "E_NO_METHOD" | "E_NOT_CALLABLE" if message.contains("Box") => Some("D025"),
            "E_TYPE_MISMATCH" | "E_IMPLICIT_CONVERSION"
                if message.contains("i32") || message.contains("i64") =>
            {
                Some("D026")
            }
            _ => None,
        };
        let _ = span;
        if let (Some(id), Some(diag)) = (id, self.diags.items.last_mut()) {
            // The structured field; `laser why`/`--human` render the ledger entry.
            // @ref LLP 0001.002#2-lexical-structure — divergence ledger
            diag.divergence = Some(id);
        }
    }

    pub fn borrowed_callback(&self, d: DefId) -> Option<DefId> {
        (self.tables.def(d).kind == DefKind::Param
            && self.tables.def(d).param_mode != Some(ParamMode::Own)
            && self
                .tables
                .def_types
                .get(&d)
                .is_some_and(|ty| matches!(self.infer.resolve(ty), Ty::Fn { .. })))
        .then_some(d)
    }
    pub fn initialize_borrowed_callback(&mut self, d: DefId) {
        if self.borrowed_callback(d).is_none() || self.flow.closure_origins.contains_key(&d) {
            return;
        }
        if let Some(node) = self.tables.def(d).node {
            self.tables.closures.insert(
                node,
                ClosureInfo {
                    captures: vec![(d, CaptureMode::View)],
                    escaping: false,
                    effects: Default::default(),
                },
            );
            self.flow.closure_origins.insert(d, vec![node]);
        }
    }

    pub fn closure_borrows(&self, e: &Expr) -> bool {
        let mut pending = self.closure_origin(e).into_iter().collect::<Vec<_>>();
        let mut seen = HashSet::new();
        while let Some(origin) = pending.pop() {
            for node in self.closure_leaves(origin) {
                if !seen.insert(node) {
                    continue;
                }
                if self.tables.closures.get(&node).is_some_and(|c| {
                    c.captures
                        .iter()
                        .any(|(_, mode)| *mode == CaptureMode::View)
                }) {
                    return true;
                }
                pending.extend(
                    self.captured_closures
                        .get(&node)
                        .into_iter()
                        .flatten()
                        .copied(),
                );
            }
        }
        false
    }
    pub fn callback_escape(&mut self, d: DefId, span: Span) {
        if let Some(origin) = self.borrowed_callback(d) {
            self.error(
                "E_VIEW_STORED",
                span,
                format!(
                    "borrowed callback {} cannot be retained; take `own {}`",
                    self.tables.def(origin).name,
                    self.tables.def(origin).name
                ),
            );
            if let Some(diag) = self.diags.items.last_mut() {
                let info = self.tables.def(origin);
                if let Some(at) = info.span {
                    diag.rewrite = Some(Rewrite {
                        edits: vec![RewriteEdit {
                            span: Span::new(at.file, at.start, at.start),
                            text: "own ".into(),
                        }],
                        explains: format!("take `own {}`", info.name),
                    });
                }
            }
        }
    }

    pub fn must_discharge(&self, ty: &Ty) -> bool {
        matches!(ty, Ty::Adt { def, .. } if self.tables.must_discharge.contains(def))
    }

    // @ref LLP 0001.018#32-lexical-structure-and-grammar — update borrows the base and clones omitted fields
    pub fn record_update(
        &mut self,
        e: &Expr,
        base: &Expr,
        fields: &[FieldInit],
        expected: Option<&Ty>,
    ) -> Ty {
        let ty = self.expr(base, expected);
        let plain = super::calls::strip_region(&self.infer.resolve(&ty));
        let Ty::Adt { def, args } = &plain else {
            self.error(
                "E_TYPE_MISMATCH",
                base.span,
                "record update requires a nominal record",
            );
            for f in fields {
                if let Some(v) = &f.value {
                    self.expr(v, None);
                }
            }
            return Ty::Error;
        };
        if self.tables.def(*def).kind != DefKind::Record || self.capability(&plain) {
            self.error(
                "E_TYPE_MISMATCH",
                base.span,
                "record update requires an ordinary nominal record",
            );
            return Ty::Error;
        }
        self.tables.record_updates.insert(e.id, *def);
        let vars = self
            .tables
            .generics
            .get(def)
            .into_iter()
            .flatten()
            .copied()
            .zip(args.iter().cloned())
            .collect();
        let declared = self.tables.fields.get(def).cloned().unwrap_or_default();
        let frozen = self.tables.def(*def).form == Some(Form::Frozen);
        let mut seen = HashSet::new();
        let borrow_mark = self.update_borrows.len();
        if let Some(place) = self
            .field_place(base)
            .or_else(|| self.place_def(base).map(|d| (d, vec![])))
        {
            self.update_borrows.push(place);
        }
        for f in fields {
            if !seen.insert(f.name.name.clone()) {
                self.error(
                    "E_DUPLICATE_DEFINITION",
                    f.span,
                    format!("duplicate field {}", f.name.name),
                );
            }
            let want = declared
                .iter()
                .find(|(n, _)| n == &f.name.name)
                .map(|(_, t)| substitute(t, &vars));
            if want.is_none() {
                self.error(
                    "E_UNKNOWN_FIELD",
                    f.span,
                    format!("{} has no field {}", self.show(&plain), f.name.name),
                );
            }
            let value = f.value.clone().unwrap_or_else(|| Expr {
                id: f.id,
                span: f.span,
                kind: ExprKind::Path(Path {
                    id: f.name.id,
                    span: f.span,
                    segments: vec![PathSegment {
                        name: f.name.clone(),
                        args: vec![],
                    }],
                }),
            });
            let got = self.expr(&value, want.as_ref());
            self.consume(&value, &got);
            self.storable(&got, f.span, frozen);
            self.escape_closure(&value);
            self.record(f.id, &got);
        }
        for (name, ty) in declared {
            if !seen.contains(&name) {
                let ty = substitute(&ty, &vars);
                if !self.has_trait(&ty, "Clone", &mut HashSet::new()) {
                    self.error(
                        "E_MISSING_BOUND",
                        base.span,
                        format!("unlisted field {name} requires Clone"),
                    );
                }
                if !self.copyable(&ty) {
                    self.effect(Effect::Alloc);
                }
            }
        }
        if matches!(
            self.tables.def(*def).form,
            Some(Form::Object | Form::Frozen)
        ) {
            self.effect(Effect::Alloc);
        }
        self.update_borrows.truncate(borrow_mark);
        plain
    }

    pub fn check_update_borrow(&mut self, root: DefId, path: &[String], span: Span) {
        if self.update_borrows.iter().any(|(d, borrowed)| {
            *d == root && (borrowed.starts_with(path) || path.starts_with(borrowed))
        }) {
            self.error(
                "E_INOUT_OVERLAP",
                span,
                "record update borrows its base until every field has been evaluated and cloned",
            );
        }
    }

    pub fn check_update_place(&mut self, e: &Expr) {
        if let Some((d, path)) = self
            .field_place(e)
            .or_else(|| self.place_def(e).map(|d| (d, vec![])))
        {
            self.check_update_borrow(d, &path, e.span);
        }
    }
}

impl Checker<'_> {
    pub fn contains_obligation(&self, ty: &Ty) -> bool {
        fn visit(c: &Checker<'_>, ty: &Ty, seen: &mut HashSet<DefId>) -> bool {
            let resolved = c.infer.resolve(ty);
            let ty = &resolved;
            match ty {
                // A generic body is checked once; an unknown payload can later be Unresolved.
                Ty::Param(_) | Ty::Infer(_) => true,
                Ty::Adt { def, args } => {
                    if c.must_discharge(ty) {
                        return true;
                    }
                    if c.adt_name(ty) == Some("Handle") {
                        return false;
                    }
                    if args.iter().any(|t| visit(c, t, seen)) {
                        return true;
                    }
                    if !seen.insert(*def) {
                        return false;
                    }
                    let vars = c
                        .tables
                        .generics
                        .get(def)
                        .into_iter()
                        .flatten()
                        .copied()
                        .zip(args.iter().cloned())
                        .collect();
                    let found = c
                        .tables
                        .newtype_inners
                        .get(def)
                        .is_some_and(|t| visit(c, &substitute(t, &vars), seen))
                        || c.tables
                            .fields
                            .get(def)
                            .into_iter()
                            .flatten()
                            .any(|(_, t)| visit(c, &substitute(t, &vars), seen))
                        || c.tables
                            .variants
                            .get(def)
                            .into_iter()
                            .flatten()
                            .any(|(_, ts)| {
                                ts.iter().any(|t| visit(c, &substitute(t, &vars), seen))
                            });
                    seen.remove(def);
                    found
                }
                Ty::Tuple(ts) => ts.iter().any(|t| visit(c, t, seen)),
                Ty::Array(_, elem) => visit(c, elem, seen),
                Ty::Region { inner, .. } => visit(c, inner, seen),
                _ => false,
            }
        }
        visit(self, ty, &mut HashSet::new())
    }

    pub fn check_obligation_intrinsic(&mut self, builtin: &str, receiver: Option<&Ty>, span: Span) {
        let receiver = receiver.map(|ty| self.infer.resolve(ty));
        let lost = match (builtin, receiver.as_ref()) {
            ("result.ok" | "result.unwrap", Some(Ty::Adt { args, .. })) => args.get(1),
            ("result.err", Some(Ty::Adt { args, .. })) => args.first(),
            ("list.clear" | "map.clear" | "hashmap.clear", receiver) => receiver,
            (
                "map.remove" | "hashmap.remove" | "set.remove" | "hashset.remove",
                Some(Ty::Adt { args, .. }),
            ) => args.first(),
            _ => None,
        };
        if lost.is_some_and(|t| self.contains_obligation(t)) {
            self.error("E_RESOURCE_UNCLOSED", span, "this operation can discard an obligation; it must be resolved, transferred, or accepted");
        }
    }

    // @ref LLP 0001.002#88-resources — a conditional discard is still a lost obligation
    pub fn check_obligation_argument(&mut self, builtin: &str, index: usize, ty: &Ty, span: Span) {
        if index == 0
            && matches!(
                builtin,
                "map.from_entries"
                    | "hashmap.from_entries"
                    | "set.from_list"
                    | "hashset.from_list"
                    | "option.unwrap_or"
                    | "option.ok_or"
                    | "patch.apply"
                    | "map.insert"
                    | "hashmap.insert"
                    | "set.insert"
                    | "hashset.insert"
                    | "list.fold"
            )
            && self.contains_obligation(&self.infer.resolve(ty))
        {
            self.error("E_RESOURCE_UNCLOSED", span, "this argument can be discarded; its obligation must be resolved, transferred, or accepted");
        }
    }

    pub fn check_collection_types(&mut self) {
        for (owner, ty, span) in self.collection_types.clone() {
            self.current = owner;
            if let Ty::Adt { def, args } = ty {
                let bounds = self
                    .tables
                    .generics
                    .get(&def)
                    .into_iter()
                    .flatten()
                    .zip(args)
                    .map(|(g, t)| (self.tables.bounds.get(g).cloned().unwrap_or_default(), t))
                    .collect::<Vec<_>>();
                for (bounds, ty) in bounds {
                    for bound in bounds {
                        self.require_trait(&ty, &bound, span);
                    }
                }
            }
        }
        self.current = None;
    }

    // @ref LLP 0001.018#34-functions-generics-and-dispatch — unresolved evidence is deferred until body-local inference finishes
    pub fn finish_trait_bounds(&mut self) {
        let owner = self.current;
        for (current, ty, bound, span) in std::mem::take(&mut self.pending_trait_bounds) {
            self.current = current;
            let ty = self.infer.resolve(&ty);
            if !self.has_trait(&ty, &bound, &mut HashSet::new()) {
                self.error(
                    "E_MISSING_BOUND",
                    span,
                    format!("{} requires trait bound {bound}", self.show(&ty)),
                );
            }
        }
        self.current = owner;
    }
}

//! Read permissions and single-owner view provenance are flow facts, not nominal types.
// @ref LLP 0001.019#2-read-only-access-a-read-mode-enforced-by-what-the-scope-touched — clones retain handle permissions
// @ref LLP 0001.019#1-zero-copy-apis-a-view-result-with-exactly-one-origin — a call's loan and its result's loan differ
use super::{Checker, StorageOrigin};
use crate::{infer::substitute, tables::*, types::*};
use laser_core::{Diagnostic, NodeId, Rewrite, RewriteEdit, Span};
use laser_syntax::ast::*;
use std::collections::HashSet;

impl Checker<'_> {
    fn shared_storage_handle(&self, ty: &Ty) -> bool {
        // LANE-STUB: Pilot/corpus fixtures lending object fields must use legal
        // value-owned origins or expect E_VIEW_ORIGIN after the G2 correction.
        match ty {
            Ty::Adt { def, .. } => {
                self.tables.def(*def).form == Some(Form::Object)
                    || self.tables.def(*def).kind == DefKind::Resource
                    || self.capability(ty)
                    || matches!(self.tables.def(*def).name.as_str(), "Handle" | "Future")
            }
            Ty::Region { inner, .. } => self.shared_storage_handle(inner),
            _ => false,
        }
    }
    pub fn handle_bearing(&self, ty: &Ty) -> bool {
        self.forbidden_path(ty, "", false, &mut HashSet::new())
            .is_some()
    }
    pub fn forbidden_path(
        &self,
        ty: &Ty,
        path: &str,
        boundary: bool,
        seen: &mut HashSet<DefId>,
    ) -> Option<String> {
        let bad = match ty {
            Ty::Fn { .. } | Ty::View { .. } | Ty::Region { .. } => true,
            Ty::Param(_) | Ty::SelfTy => true,
            Ty::Infer(_) | Ty::Error => boundary,
            Ty::Adt { .. } => {
                // Opaque builtins have no fields to reveal their retained backing.
                self.shared_storage_handle(ty)
                    || matches!(self.adt_name(ty), Some("Cursor" | "Slice"))
            }
            _ => false,
        };
        if bad {
            return Some(path.into());
        }
        match ty {
            Ty::Tuple(ts) => ts
                .iter()
                .enumerate()
                .find_map(|(i, t)| self.forbidden_path(t, &format!("{path}.{i}"), boundary, seen)),
            Ty::Array(_, t) => self.forbidden_path(t, &format!("{path}[]"), boundary, seen),
            Ty::Adt { def, args } => {
                if !seen.insert(*def) {
                    // Repeated nominal definitions stop field expansion, but a
                    // nested instantiation can still carry forbidden arguments.
                    return args.iter().find_map(|t| {
                        self.forbidden_path(t, &format!("{path}[]"), boundary, seen)
                    });
                }
                let vars = self
                    .tables
                    .generics
                    .get(def)
                    .into_iter()
                    .flatten()
                    .copied()
                    .zip(args.iter().cloned())
                    .collect();
                let mut result =
                    self.tables
                        .fields
                        .get(def)
                        .into_iter()
                        .flatten()
                        .find_map(|(n, t)| {
                            self.forbidden_path(
                                &substitute(t, &vars),
                                &format!("{path}.{n}"),
                                boundary,
                                seen,
                            )
                        });
                if result.is_none() {
                    result = self
                        .tables
                        .variants
                        .get(def)
                        .into_iter()
                        .flatten()
                        .find_map(|(v, ts)| {
                            ts.iter().enumerate().find_map(|(i, t)| {
                                self.forbidden_path(
                                    &substitute(t, &vars),
                                    &format!("{path}.{}.{i}", self.tables.def(*v).name),
                                    boundary,
                                    seen,
                                )
                            })
                        });
                }
                if result.is_none() {
                    result = args
                        .iter()
                        .find_map(|t| self.forbidden_path(t, &format!("{path}[]"), boundary, seen));
                }
                if result.is_none() {
                    result = self.tables.newtype_inners.get(def).and_then(|t| {
                        self.forbidden_path(&substitute(t, &vars), path, boundary, seen)
                    });
                }
                seen.remove(def);
                result
            }
            _ => None,
        }
    }
    pub fn read_path(&self, e: &Expr) -> bool {
        if self.tables.read_paths.contains(&e.id) {
            return true;
        }
        match &e.kind {
            ExprKind::Path(_) => self
                .place_def(e)
                .is_some_and(|d| self.flow.read.contains(&d)),
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => self.read_path(base),
            _ => false,
        }
    }
    pub fn check_read_argument(&mut self, e: &Expr, ty: &Ty, mode: ParamMode, receiver: bool) {
        if !self.read_path(e) || !self.handle_bearing(ty) {
            return;
        }
        if mode == ParamMode::Inout || (receiver && mode == ParamMode::Default) {
            self.error("E_READ_WRITE",e.span,"read access cannot call a mutating method or pass inout; declare read self or a read parameter");
        } else if mode != ParamMode::Read {
            self.error("E_READ_ESCAPE",e.span,"read handles cannot escape to an unrestricted parameter; declare a read parameter or copy handle-free data");
        }
    }
    pub fn check_read_escape(&mut self, e: &Expr) {
        if self.read_path(e) && self.tables.ty(e.id).is_some_and(|t| self.handle_bearing(t)) {
            self.error(
                "E_READ_ESCAPE",
                e.span,
                "read handles cannot be stored or returned; copy handle-free data",
            );
        }
    }
    pub fn bind_access(&mut self, d: DefId, e: &Expr) {
        if self.result_views.contains(&e.id) {
            self.flow.result_views.insert(d);
        } else {
            self.flow.result_views.remove(&d);
        }
        if self.read_path(e)
            && self
                .tables
                .def_types
                .get(&d)
                .is_some_and(|t| self.handle_bearing(t))
        {
            self.flow.read.insert(d);
            self.tables.read_bindings.insert(d);
        } else {
            self.flow.read.remove(&d);
        }
        self.bind_storage_origin(d, e);
    }
    pub fn bind_storage_origin(&mut self, d: DefId, e: &Expr) {
        // @ref LLP 0001.019#1-zero-copy-apis-a-view-result-with-exactly-one-origin — a fresh alternative must survive a branch union
        let origins = self
            .storage_origins
            .get(&e.id)
            .cloned()
            .filter(|os| !os.is_empty())
            .unwrap_or_else(|| vec![StorageOrigin::Unknown]);
        self.flow.origins.insert(d, origins);
    }
    pub fn pattern_access(&mut self, p: &Pattern, source: &Expr) {
        self.pattern_access_from(p, source, false);
    }
    fn pattern_access_from(&mut self, p: &Pattern, source: &Expr, crossed: bool) {
        let crossed = crossed
            || (matches!(
                p.kind,
                PatternKind::Tuple(_)
                    | PatternKind::TupleStruct { .. }
                    | PatternKind::Record { .. }
            ) && self
                .tables
                .ty(p.id)
                .is_some_and(|t| self.shared_storage_handle(t)));
        let mut ids = vec![p.id];
        match &p.kind {
            PatternKind::Binding { sub, .. } => {
                if let Some(p) = sub {
                    self.pattern_access_from(p, source, crossed);
                }
            }
            PatternKind::Tuple(ps) | PatternKind::TupleStruct { fields: ps, .. } => {
                for p in ps {
                    self.pattern_access_from(p, source, crossed);
                }
            }
            PatternKind::Record { fields, .. } => {
                for f in fields {
                    if let Some(p) = &f.pat {
                        self.pattern_access_from(p, source, crossed);
                    } else {
                        ids.push(f.id);
                    }
                }
            }
            _ => {}
        }
        for id in ids {
            if let Some(Res::Def(d)) = self.tables.res(id) {
                if self.tables.def(d).kind == DefKind::Local {
                    self.bind_access(d, source);
                    if crossed {
                        for origin in self.flow.origins.get_mut(&d).into_iter().flatten() {
                            if let StorageOrigin::Input { crossed, .. } = origin {
                                *crossed = true;
                            }
                        }
                    }
                }
            }
        }
    }
    pub fn record_access(&mut self, e: &Expr, ty: &Ty) {
        fn tail(b: &Block) -> Option<NodeId> {
            match &b.stmts.last()?.kind {
                StmtKind::Expr(e) => Some(e.id),
                StmtKind::Provide { body, .. } | StmtKind::Region { body, .. } => tail(body),
                _ => None,
            }
        }
        let sources: Vec<NodeId> = match &e.kind {
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => vec![base.id],
            ExprKind::MethodCall {
                receiver, method, ..
            } if method.name == "clone" => vec![receiver.id],
            ExprKind::RecordUpdate { base, .. } => vec![base.id],
            ExprKind::Block(b) => tail(b).into_iter().collect(),
            ExprKind::If { then, else_, .. } => tail(then)
                .into_iter()
                .chain(else_.iter().map(|e| e.id))
                .collect(),
            ExprKind::Match { arms, .. } => arms.iter().map(|a| a.body.id).collect(),
            _ => vec![],
        };
        if sources.iter().any(|n| self.result_views.contains(n))
            || self
                .place_def(e)
                .is_some_and(|d| self.flow.result_views.contains(&d))
        {
            self.result_views.insert(e.id);
        }
        let read = self.read_path(e) || sources.iter().any(|n| self.tables.read_paths.contains(n));
        if read && self.handle_bearing(ty) {
            self.tables.read_paths.insert(e.id);
        }
        if let ExprKind::Path(_) = &e.kind {
            if let Some(d) = self.place_def(e) {
                let origins = self.flow.origins.get(&d).cloned().unwrap_or_else(|| {
                    vec![StorageOrigin::Input {
                        root: d,
                        crossed: false,
                    }]
                });
                self.storage_origins.insert(e.id, origins);
            }
        } else if !matches!(e.kind, ExprKind::RecordUpdate { .. })
            && !matches!(&e.kind,ExprKind::MethodCall {method,..} if method.name=="clone")
            && !self.storage_origins.contains_key(&e.id)
            && !sources.is_empty()
        {
            let mut origins = sources
                .iter()
                .flat_map(|n| {
                    self.storage_origins
                        .get(n)
                        .filter(|os| !os.is_empty())
                        .cloned()
                        .unwrap_or_else(|| vec![StorageOrigin::Unknown])
                })
                .collect::<Vec<_>>();
            // @ref LLP 0001.019#1-zero-copy-apis-a-view-result-with-exactly-one-origin — the containing shared owner matters even when the selected field is plain bytes
            let crossed = match &e.kind {
                ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => {
                    self.tables
                        .ty(base.id)
                        .is_some_and(|t| self.shared_storage_handle(t))
                        || self.shared_storage_handle(ty)
                }
                _ => false,
            };
            if crossed {
                for origin in &mut origins {
                    if let StorageOrigin::Input { crossed, .. } = origin {
                        *crossed = true;
                    }
                }
            }
            origins.sort();
            origins.dedup();
            self.storage_origins.insert(e.id, origins);
        }
    }
    pub fn view_signature(&mut self, d: DefId, f: &FnDecl) {
        let Some(Type {
            kind: TypeKind::At { name, .. },
            span,
            ..
        }) = &f.ret
        else {
            return;
        };
        let Some(binding) = self.lookup(&name.name) else {
            return;
        };
        if self.adt_name(self.tables.def_types.get(&binding).unwrap_or(&Ty::Error))
            == Some("Region")
        {
            return;
        }
        let sig = self.tables.fn_sigs[&d].clone();
        let parameter = sig.params.iter().position(|(p, _, _)| *p == binding);
        let mode = parameter.map(|i| sig.params[i].1).or(sig.self_mode);
        if !matches!(sig.ret, Ty::View { .. }) {
            self.error(
                "E_UNSUPPORTED",
                *span,
                "scoped aggregates are deferred; @p requires a view result",
            );
            return;
        }
        if !matches!(mode, Some(ParamMode::Default | ParamMode::Inout)) {
            self.error(
                "E_VIEW_ORIGIN",
                *span,
                "view origin must be a default-mode or inout parameter",
            );
            return;
        }
        if matches!(sig.ret, Ty::View { mutable: true, .. }) && mode != Some(ParamMode::Inout) {
            self.error(
                "E_VIEW_ORIGIN",
                *span,
                "a mutable view requires an inout origin",
            );
            return;
        }
        self.tables.view_origins.insert(
            d,
            ViewOrigin {
                parameter,
                mode: mode.unwrap(),
            },
        );
    }
    pub fn check_view_return(&mut self, e: &Expr) {
        let Some(d) = self.current else {
            return;
        };
        let Some(origin) = self.tables.view_origins.get(&d) else {
            return;
        };
        if self.tables.ty(e.id) == Some(&Ty::Never) {
            return;
        }
        let root = origin
            .parameter
            .map(|i| self.tables.fn_sigs[&d].params[i].0)
            .or_else(|| {
                self.tables
                    .defs
                    .iter()
                    .enumerate()
                    .find(|(_, i)| i.parent == Some(d) && i.name == "self")
                    .map(|(i, _)| DefId(i as u32))
            });
        let valid = self
            .storage_origins
            .get(&e.id)
            .is_some_and(|os| !os.is_empty() && os.iter().all(|o| matches!(o, StorageOrigin::Input { root: r, crossed: false } if Some(*r) == root)));
        self.mark_view_return(e, d);
        if !valid {
            self.error("E_VIEW_ORIGIN",e.span,"returned view is not derived solely from storage the named input owns; return an index and let the caller slice, or copy");
        }
    }
    fn mark_view_return(&mut self, e: &Expr, def: DefId) {
        self.tables.view_returns.insert(e.id, def);
        match &e.kind {
            ExprKind::Block(b) => self.mark_view_tail(b, def),
            ExprKind::If { then, else_, .. } => {
                self.mark_view_tail(then, def);
                if let Some(e) = else_ {
                    self.mark_view_return(e, def);
                }
            }
            ExprKind::Match { arms, .. } => {
                for arm in arms {
                    self.mark_view_return(&arm.body, def);
                }
            }
            _ => {}
        }
    }
    fn mark_view_tail(&mut self, b: &Block, def: DefId) {
        // @ref LLP 0001.019#1-zero-copy-apis-a-view-result-with-exactly-one-origin — nested return cleanup must already observe the result reservation
        self.tables.view_returns.insert(b.id, def);
        if let Some(stmt) = b.stmts.last() {
            match &stmt.kind {
                StmtKind::Expr(e) => self.mark_view_return(e, def),
                StmtKind::Provide { body, .. } | StmtKind::Region { body, .. } => {
                    self.mark_view_tail(body, def)
                }
                _ => {}
            }
        }
    }
    pub fn check_view_tail(&mut self, b: &Block) {
        if let Some(def) = self
            .current
            .filter(|d| self.tables.view_origins.contains_key(d))
        {
            self.mark_view_tail(b, def);
        }
        if let Some(s) = b.stmts.last() {
            match &s.kind {
                StmtKind::Expr(e) => self.check_view_return(e),
                StmtKind::Provide { body, .. } | StmtKind::Region { body, .. } => {
                    self.check_view_tail(body)
                }
                _ => {}
            }
        }
    }
    pub fn lend_result(&mut self, e: &Expr, sig: &FnSig, receiver: Option<&Expr>, args: &[Expr]) {
        let Some(origin) = self.tables.view_origins.get(&sig.def).cloned() else {
            return;
        };
        let Some(backing) = origin.parameter.and_then(|i| args.get(i)).or_else(|| {
            if origin.parameter.is_none() {
                receiver
            } else {
                None
            }
        }) else {
            return;
        };
        self.result_views.insert(e.id);
        self.tables.view_loans.insert(
            e.id,
            ViewLoan {
                backing: backing.id,
                mode: origin.mode,
            },
        );
        self.storage_origins.insert(
            e.id,
            self.storage_origins
                .get(&backing.id)
                .cloned()
                .unwrap_or_default(),
        );
        if self.read_path(backing) {
            self.tables.read_paths.insert(e.id);
        }
    }
    pub fn read_parameter(&mut self, d: DefId, mode: ParamMode, span: Span, name_span: Span) {
        if mode != ParamMode::Read || self.tables.def_types.get(&d).is_none_or(Ty::is_error) {
            return;
        }
        if self
            .tables
            .def_types
            .get(&d)
            .is_some_and(|t| self.handle_bearing(t))
        {
            self.tables.read_bindings.insert(d);
        } else {
            self.diags.push(
                Diagnostic::warning(
                    "W_READ_REDUNDANT",
                    span,
                    "read on handle-free data is equivalent to the default mode",
                )
                .with_rewrite(Rewrite {
                    edits: vec![RewriteEdit {
                        span: Span::new(span.file, span.start, name_span.start),
                        text: String::new(),
                    }],
                    explains: "remove redundant read mode".into(),
                }),
            );
        }
    }
}

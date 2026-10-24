//! Cheap ownership and containment checks; unsupported analyses are explicit.
//! @ref LLP 0001.002#85-legal-combinations — storage containment matrix
use crate::{
    builtins,
    check::{Checker, Flow, StorageOrigin},
    infer::{map_ty, substitute},
    tables::*,
    types::*,
};
use laser_core::{NodeId, Span};
use laser_syntax::ast::*;
use std::collections::{HashMap, HashSet};
impl Checker<'_> {
    pub fn capability(&self, t: &Ty) -> bool {
        matches!(
            self.adt_name(t),
            Some(
                "Caps"
                    | "Clock"
                    | "Net"
                    | "Console"
                    | "Random"
                    | "Env"
                    | "Args"
                    | "Fs"
                    | "Dir"
                    | "HttpClient"
            )
        )
    }
    pub fn resource(&self, t: &Ty) -> bool {
        match t {
            Ty::Adt { def, .. } => self.tables.def(*def).kind == DefKind::Resource,
            Ty::Region { inner, .. } => self.resource(inner),
            _ => false,
        }
    }
    pub fn accountable(&self, t: &Ty) -> bool {
        !self.copyable(t) && (self.contains_resource_owner(t) || self.adt_name(t) == Some("Future"))
    }
    pub fn contains_resource_owner(&self, t: &Ty) -> bool {
        fn visit(c: &Checker<'_>, t: &Ty, seen: &mut HashSet<DefId>) -> bool {
            if c.resource(t) {
                return true;
            }
            match t {
                Ty::Adt { def, args } => {
                    if c.adt_name(t) == Some("Handle") {
                        return false;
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
                        || args.iter().any(|t| visit(c, t, seen))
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
        visit(self, t, &mut HashSet::new())
    }
    pub fn copyable(&self, t: &Ty) -> bool {
        crate::is_copyable(&self.tables, t)
    }
    pub fn require_trait(&mut self, t: &Ty, name: &str, span: Span) {
        let t = self.infer.resolve(t);
        if crate::infer::unresolved(&t) {
            self.pending_trait_bounds
                .push((self.current, t, name.into(), span));
            return;
        }
        if !self.has_trait(&t, name, &mut HashSet::new()) {
            self.error(
                "E_MISSING_BOUND",
                span,
                format!("{} requires trait bound {name}", self.show(&t)),
            );
        }
    }
    pub(crate) fn has_trait(
        &self,
        t: &Ty,
        name: &str,
        visited: &mut HashSet<(DefId, String)>,
    ) -> bool {
        if matches!(t, Ty::Error | Ty::Never) {
            return true;
        }
        if name == "From" {
            return self.tables.from_impls.keys().any(|(_, target)| target == t);
        }
        if name == "Schema" {
            return self.has_schema(t, &mut HashSet::new());
        }
        if !["Eq", "Ord", "Clone", "Debug", "Display", "Default", "Hash"].contains(&name) {
            return false;
        }
        match t {
            Ty::Param(d) => self
                .tables
                .bounds
                .get(d)
                .is_some_and(|bs| bs.iter().any(|b| b == name || (name == "Eq" && b == "Ord"))),
            Ty::Bool | Ty::Int(_) | Ty::Str | Ty::Bytes | Ty::Unit => true,
            Ty::Float(_) => !matches!(name, "Ord" | "Hash"),
            Ty::Fn { .. } => name == "Clone",
            Ty::Tuple(ts) => ts.iter().all(|t| self.has_trait(t, name, visited)),
            Ty::Array(_, elem) => self.has_trait(elem, name, visited),
            Ty::Region { inner, .. } => self.has_trait(inner, name, visited),
            Ty::Adt { def, args } => {
                let info = self.tables.def(*def);
                if let Some(inner) = self.tables.newtype_inners.get(def) {
                    if name == "Default" {
                        return false;
                    }
                    if !visited.insert((*def, name.into())) {
                        return false;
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
                    let good = self.has_trait(&substitute(inner, &vars), name, visited);
                    visited.remove(&(*def, name.into()));
                    return good;
                }
                let builtin = info.span.is_none();
                if self.adt_name(t) == Some("Future") {
                    return false;
                }
                if info.form == Some(Form::Object) && matches!(name, "Clone" | "Eq") {
                    return true;
                }
                if (info.form == Some(Form::Frozen) || self.adt_name(t) == Some("Handle"))
                    && name == "Clone"
                {
                    return true;
                }
                if self.capability(t) || info.kind == DefKind::Resource {
                    return matches!(name, "Debug") || (name == "Clone" && self.capability(t));
                }
                let structural = matches!(name, "Eq" | "Clone")
                    && matches!(info.form, Some(Form::Value | Form::Frozen));
                if !builtin
                    && !structural
                    && !self.tables.derives.get(def).is_some_and(|ds| {
                        ds.iter().any(|d| d == name || (name == "Eq" && d == "Ord"))
                    })
                {
                    return false;
                }
                if !visited.insert((*def, name.into())) {
                    return true;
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
                let good = if builtin && !matches!(info.kind, DefKind::Enum | DefKind::Record) {
                    args.iter().all(|t| self.has_trait(t, name, visited))
                } else {
                    self.tables
                        .fields
                        .get(def)
                        .into_iter()
                        .flatten()
                        .all(|(_, t)| self.has_trait(&substitute(t, &vars), name, visited))
                        && self
                            .tables
                            .variants
                            .get(def)
                            .into_iter()
                            .flatten()
                            .all(|(_, ts)| {
                                ts.iter()
                                    .all(|t| self.has_trait(&substitute(t, &vars), name, visited))
                            })
                };
                visited.remove(&(*def, name.into()));
                good
            }
            _ => false,
        }
    }
    pub fn check_containment(&mut self) {
        let defs = self
            .tables
            .defs
            .iter()
            .enumerate()
            .filter(|(_, d)| {
                d.span.is_some()
                    && matches!(
                        d.kind,
                        DefKind::Record
                            | DefKind::Enum
                            | DefKind::Resource
                            | DefKind::Newtype
                            | DefKind::Refinement
                    )
            })
            .map(|(i, _)| DefId(i as u32))
            .collect::<Vec<_>>();
        for d in defs {
            self.current = Some(d);
            let span = self
                .tables
                .def(d)
                .span
                .unwrap_or(Span::new(laser_core::FileId(0), 0, 0));
            let frozen = self.tables.def(d).form == Some(Form::Frozen);
            let mut fields = self.tables.fields.get(&d).cloned().unwrap_or_default();
            if let Some(inner) = self.tables.newtype_inners.get(&d) {
                fields.push(("inner".into(), inner.clone()));
            }
            for (variant, _) in self.tables.variants.get(&d).into_iter().flatten() {
                fields.extend(
                    self.tables
                        .fields
                        .get(variant)
                        .into_iter()
                        .flatten()
                        .map(|(n, t)| {
                            (format!("{}.{n}", self.tables.def(*variant).name), t.clone())
                        }),
                );
            }
            for (name, t) in fields {
                if self.tables.def(d).form == Some(Form::Object) {
                    let field_span = self
                        .tables
                        .defs
                        .iter()
                        .enumerate()
                        .find(|(_, f)| {
                            f.parent == Some(d) && f.kind == DefKind::Field && f.name == name
                        })
                        .and_then(|(i, _)| self.field_type_spans.get(&DefId(i as u32)))
                        .copied()
                        .unwrap_or(span);
                    self.object_field(&t, field_span, true);
                }
                self.storable(&t, span, frozen);
                if self
                    .tables
                    .derives
                    .get(&d)
                    .is_some_and(|ds| ds.iter().any(|n| n == "Schema"))
                    && !self.has_schema(&t, &mut HashSet::new())
                {
                    self.error(
                        "E_MISSING_BOUND",
                        span,
                        format!("field {name} requires Schema"),
                    );
                }
            }
            if let Some(ty) = self.tables.def_types.get(&d).cloned() {
                for name in self.tables.derives.get(&d).cloned().unwrap_or_default() {
                    // @ref LLP 0001.019#3-data-shaping-two-generated-declaration-forms-and-one-derive — enum From validation reports invalid payloads during expansion
                    if name == "From" && self.tables.def(d).kind == DefKind::Enum {
                        continue;
                    }
                    self.require_trait(&ty, &name, span);
                }
            }
        }
        self.current = None;
    }
    pub fn object_field(&mut self, ty: &Ty, span: Span, rewrite: bool) {
        // @ref LLP 0001.002#85-legal-combinations — a copied object handle cannot carry an accountable owner
        if self.contains_resource_owner(ty) {
            self.error(
                "E_RESOURCE_IN_OBJECT",
                span,
                "an object field may hold a resource only as Handle<R>",
            );
            if rewrite && self.resource(ty) {
                let text = format!("Handle<{}>", self.show(ty));
                if let Some(d) = self.diags.items.last_mut() {
                    d.rewrite = Some(laser_core::Rewrite {
                        edits: vec![laser_core::RewriteEdit { span, text }],
                        explains: "keep the resource owner outside the object and store its handle"
                            .into(),
                    });
                }
            }
        }
    }
    pub fn storable(&mut self, t: &Ty, span: Span, frozen: bool) {
        let mut problems = HashSet::new();
        self.containment(t, frozen, &mut HashSet::new(), &mut problems);
        for (code, msg) in [
            (
                "E_RESOURCE_IN_OBJECT",
                "an object field may hold a resource only as Handle<R>",
            ),
            (
                "E_VIEW_STORED",
                "views cannot be stored in records, enums, or collections",
            ),
            (
                "E_OBJECT_IN_FROZEN",
                "frozen payload cannot contain an object handle",
            ),
            (
                "E_REGION_ESCAPE",
                "region values cannot be stored in owned data",
            ),
            (
                "E_RESOURCE_UNCLOSED",
                "resource owners cannot be stored in frozen data",
            ),
        ] {
            if problems.contains(code) {
                self.error(code, span, msg);
            }
        }
    }
    fn containment(
        &self,
        t: &Ty,
        frozen: bool,
        visited: &mut HashSet<DefId>,
        problems: &mut HashSet<&'static str>,
    ) {
        match t {
            Ty::View { .. } => {
                problems.insert("E_VIEW_STORED");
            }
            Ty::Region { .. } => {
                problems.insert("E_REGION_ESCAPE");
            }
            Ty::Adt { def, args } => {
                let d = self.tables.def(*def);
                if self.adt_name(t) == Some("Handle") {
                    return;
                }
                if d.form == Some(Form::Object) && self.contains_resource_owner(t) {
                    problems.insert("E_RESOURCE_IN_OBJECT");
                }
                let frozen = frozen || d.form == Some(Form::Frozen);
                if frozen && d.form == Some(Form::Object) {
                    problems.insert("E_OBJECT_IN_FROZEN");
                }
                if frozen && d.kind == DefKind::Resource {
                    problems.insert("E_RESOURCE_UNCLOSED");
                }
                for t in args {
                    self.containment(t, frozen, visited, problems);
                }
                if visited.insert(*def) {
                    let vars = self
                        .tables
                        .generics
                        .get(def)
                        .into_iter()
                        .flatten()
                        .copied()
                        .zip(args.iter().cloned())
                        .collect();
                    if let Some(inner) = self.tables.newtype_inners.get(def) {
                        self.containment(&substitute(inner, &vars), frozen, visited, problems);
                    }
                    for (_, t) in self.tables.fields.get(def).into_iter().flatten() {
                        self.containment(&substitute(t, &vars), frozen, visited, problems);
                    }
                    for (_, ts) in self.tables.variants.get(def).into_iter().flatten() {
                        for t in ts {
                            self.containment(&substitute(t, &vars), frozen, visited, problems);
                        }
                    }
                    visited.remove(def);
                }
            }
            Ty::Tuple(ts) => {
                for t in ts {
                    self.containment(t, frozen, visited, problems);
                }
            }
            Ty::Array(_, elem) => self.containment(elem, frozen, visited, problems),
            _ => {}
        }
    }
    pub fn contains_region(&self, t: &Ty, region: DefId) -> bool {
        if let Ty::Region { region: r, .. } = t {
            if *r == region {
                return true;
            }
        }
        let mut found = false;
        map_ty(t, &mut |t| {
            found |= self.contains_region(t, region);
            t.clone()
        });
        found
    }
    pub fn escape_region(&mut self, t: &Ty, destination: Option<DefId>, span: Span) {
        let mut regions = vec![];
        collect_regions(t, &mut regions);
        for r in regions {
            if destination.is_none()
                && self.contains_region(&self.ret, r)
                && self
                    .tables
                    .defs
                    .get(r.0 as usize)
                    .is_some_and(|d| d.kind == DefKind::Param)
            {
                continue;
            }
            if !destination
                .is_some_and(|d| self.local_regions.get(&d).is_some_and(|rs| rs.contains(&r)))
            {
                self.error(
                    "E_REGION_ESCAPE",
                    span,
                    format!(
                        "{} escapes its region; promote the retained value",
                        self.show(t)
                    ),
                );
                break;
            }
        }
    }
    pub fn place_def(&self, e: &Expr) -> Option<DefId> {
        match &e.kind {
            ExprKind::Path(p) => self.tables.res(p.id).and_then(|r| match r {
                Res::Def(d) | Res::SelfValue(d) => Some(d),
                _ => None,
            }),
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => self.place_def(base),
            _ => None,
        }
    }
    pub fn project_base(&mut self, e: &Expr) -> Ty {
        let old = self.projecting;
        self.projecting = true;
        let ty = self.expr(e, None);
        self.projecting = old;
        ty
    }
    pub fn field_place(&self, e: &Expr) -> Option<(DefId, Vec<String>)> {
        match &e.kind {
            ExprKind::Path(_) => self.place_def(e).map(|d| (d, vec![])),
            ExprKind::Field { base, name } => {
                let (d, mut path) = self.field_place(base)?;
                path.push(name.name.clone());
                Some((d, path))
            }
            _ => None,
        }
    }
    pub fn check_partial_use(&mut self, e: &Expr) {
        if self.projecting {
            return;
        }
        let place = match &e.kind {
            ExprKind::Index { base, .. } => base,
            _ => e,
        };
        if let Some((d, path)) = self.field_place(place) {
            self.postcondition_read(d, path.clone(), e.span);
            if self.flow.partial_moves.iter().any(|(root, moved)| {
                *root == d && (path.starts_with(moved) || moved.starts_with(&path))
            }) {
                self.error(
                    "E_USE_AFTER_MOVE",
                    e.span,
                    format!(
                        "{}.{} was partially moved",
                        self.tables.def(d).name,
                        path.join(".")
                    ),
                );
            }
        }
    }
    fn owned_field_place(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Path(_) => self.place_def(e).is_some_and(|d| {
                matches!(self.tables.def(d).kind, DefKind::Local | DefKind::Param)
                    && matches!(self.tables.def(d).param_mode, None | Some(ParamMode::Own))
            }),
            ExprKind::Field { base, .. } => {
                let owned = match self.tables.ty(base.id) {
                    Some(Ty::Tuple(_)) => true,
                    Some(Ty::Adt { def, .. }) => {
                        self.tables.def(*def).form == Some(Form::Value)
                            || self.tables.def(*def).kind == DefKind::Resource
                    }
                    _ => false,
                };
                owned && self.owned_field_place(base)
            }
            _ => false,
        }
    }
    fn resource_remainders(&self, d: DefId, t: &Ty, path: Vec<String>, out: &mut Vec<Vec<String>>) {
        if self.flow.moved.contains(&d)
            || self
                .flow
                .partial_moves
                .iter()
                .any(|(root, moved)| *root == d && path.starts_with(moved))
        {
            return;
        }
        if !self.accountable(t) {
            return;
        }
        let fields = match t {
            Ty::Adt { def, args }
                if !self.resource(t) || (Some(d) == self.closing_self && path.is_empty()) =>
            {
                let vars = self
                    .tables
                    .generics
                    .get(def)
                    .into_iter()
                    .flatten()
                    .copied()
                    .zip(args.iter().cloned())
                    .collect();
                self.tables.fields.get(def).map(|fs| {
                    fs.iter()
                        .map(|(n, t)| (n.clone(), substitute(t, &vars)))
                        .collect::<Vec<_>>()
                })
            }
            Ty::Tuple(ts) => Some(
                ts.iter()
                    .enumerate()
                    .map(|(n, t)| (n.to_string(), t.clone()))
                    .collect(),
            ),
            _ => None,
        };
        if let Some(fields) = fields {
            for (name, ty) in fields {
                let mut child = path.clone();
                child.push(name);
                self.resource_remainders(d, &ty, child, out);
            }
        } else {
            out.push(path);
        }
    }
    pub fn register_resource(&mut self, d: DefId, ty: &Ty) {
        self.register_resource_at(d, ty, vec![]);
    }
    pub fn register_resource_at(&mut self, d: DefId, ty: &Ty, path: Vec<String>) {
        let mut paths = vec![];
        self.resource_remainders(d, ty, path, &mut paths);
        for path in paths {
            self.flow.resources.insert(d);
            self.flow.resource_fields.insert((d, path));
        }
    }
    pub fn move_resource_place(&mut self, d: DefId, path: &[String]) {
        self.flow
            .resource_fields
            .retain(|(root, field)| *root != d || !field.starts_with(path));
        if !self.flow.resource_fields.iter().any(|(root, _)| *root == d) {
            self.flow.resources.remove(&d);
        }
    }
    pub fn use_def(&mut self, d: DefId, span: Span) {
        if !self.projecting {
            self.postcondition_read(d, vec![], span);
        }
        if self.flow.moved.contains(&d)
            || (!self.projecting && self.flow.partial_moves.iter().any(|(root, _)| *root == d))
        {
            self.error(
                "E_USE_AFTER_MOVE",
                span,
                format!("{} was moved", self.tables.def(d).name),
            );
        }
        self.capture_def(d);
    }
    pub fn capture_def(&mut self, d: DefId) {
        for (outer, captured) in &mut self.capture_stack {
            if outer.contains(&d) {
                captured.insert(d);
            }
        }
    }
    pub fn consume(&mut self, e: &Expr, t: &Ty) {
        self.flow.temporaries.remove(&e.id);
        let t = self.infer.resolve(t);
        if self.copyable(&t) {
            return;
        }
        if self.ghost_context {
            self.unsupported(e.span, "ownership consumption inside ghost code");
            return;
        }
        if self.clause_context {
            self.unsupported(e.span, "ownership consumption inside specification clause");
            return;
        }
        self.check_update_place(e);
        if matches!(e.kind, ExprKind::Field { .. }) && self.owned_field_place(e) {
            if let Some((d, path)) = self.field_place(e) {
                self.move_resource_place(d, &path);
                self.flow.partial_moves.insert((d, path));
                self.tables.moves.insert(e.id);
            }
            return;
        }
        if matches!(e.kind, ExprKind::Index { .. } | ExprKind::Field { .. }) {
            self.error(
                "E_MOVE_OUT_OF_PLACE",
                e.span,
                format!("cannot move {} out of a place; use .clone()", self.show(&t)),
            );
            return;
        }
        if let Some(d) = self.place_def(e) {
            if !matches!(self.tables.def(d).kind, DefKind::Local | DefKind::Param) {
                return;
            }
            if matches!(
                self.tables.def(d).param_mode,
                Some(ParamMode::Default | ParamMode::Read)
            ) {
                self.error(
                    "E_MOVE_OUT_OF_PLACE",
                    e.span,
                    format!(
                        "{} is a default-mode view; use .clone() or own",
                        self.tables.def(d).name
                    ),
                );
                return;
            }
            self.flow.moved.insert(d);
            self.move_resource_place(d, &[]);
        }
        self.tables.moves.insert(e.id);
    }
    pub fn mutable_place(&mut self, e: &Expr, t: &Ty) {
        self.check_update_place(e);
        self.check_mutable_access(e, t);
    }
    pub fn check_mutable_access(&mut self, e: &Expr, t: &Ty) {
        if self.read_path(e) {
            self.error(
                "E_READ_WRITE",
                e.span,
                "cannot write through a read binding",
            );
            return;
        }
        let allowed = self.place_mutable(e);
        if !allowed && !t.is_error() {
            self.error(
                "E_ASSIGN_IMMUTABLE",
                e.span,
                "assignment/inout requires let mut, an inout parameter, or an object place",
            );
        }
    }
    fn place_mutable(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Path(_) => self.place_def(e).is_some_and(|d| {
                self.tables.def(d).mutable
                    || self.tables.def(d).param_mode == Some(ParamMode::Inout)
            }),
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => {
                let ty = self
                    .tables
                    .ty(base.id)
                    .map(crate::check::calls::strip_region);
                match ty {
                    Some(Ty::View { mutable, .. }) => mutable,
                    Some(Ty::Bytes | Ty::Str) => false,
                    Some(Ty::Adt { def, .. })
                        if self.tables.def(def).form == Some(Form::Frozen) =>
                    {
                        false
                    }
                    Some(Ty::Adt { def, .. })
                        if self.tables.def(def).form == Some(Form::Object) =>
                    {
                        true
                    }
                    _ => self.place_mutable(base),
                }
            }
            _ => false,
        }
    }
    pub fn discard_temporaries(&mut self, retained: &HashSet<NodeId>, span: Span) {
        let mut discarded = self
            .flow
            .temporaries
            .keys()
            .filter(|n| !retained.contains(n))
            .copied()
            .collect::<Vec<_>>();
        discarded.sort_by_key(|n| n.0);
        for node in discarded {
            if let Some(ty) = self.flow.temporaries.remove(&node) {
                self.error(
                    "E_RESOURCE_UNCLOSED",
                    span,
                    format!(
                        "discarded {} temporary must be closed or transferred",
                        self.show(&ty)
                    ),
                );
            }
        }
    }
    pub fn check_live_resources(&mut self, span: Span) {
        let mut fields = self
            .flow
            .resource_fields
            .iter()
            .cloned()
            .collect::<Vec<_>>();
        fields.sort();
        for (d, path) in fields {
            let name = if path.is_empty() {
                self.tables.def(d).name.clone()
            } else {
                format!("{}.{}", self.tables.def(d).name, path.join("."))
            };
            self.error(
                "E_RESOURCE_UNCLOSED",
                span,
                format!("resource {name} is not closed on this path"),
            );
        }
        self.flow.resources.clear();
        self.flow.resource_fields.clear();
    }
    pub fn merge_flow(&self, a: &Flow, b: &Flow) -> Flow {
        if a.terminated && !b.terminated {
            return b.clone();
        }
        if b.terminated && !a.terminated {
            return a.clone();
        }
        let mut closure_origins = a.closure_origins.clone();
        for (d, sources) in &b.closure_origins {
            let joined = closure_origins.entry(*d).or_default();
            joined.extend(sources);
            joined.sort();
            joined.dedup();
        }
        let mut origins = HashMap::new();
        for d in a.origins.keys().chain(b.origins.keys()) {
            let original = vec![StorageOrigin::Input {
                root: *d,
                crossed: false,
            }];
            let mut entry = a.origins.get(d).unwrap_or(&original).clone();
            entry.extend(b.origins.get(d).unwrap_or(&original));
            entry.sort();
            entry.dedup();
            origins.insert(*d, entry);
        }
        Flow {
            result_views: a.result_views.union(&b.result_views).copied().collect(),
            read: a.read.union(&b.read).copied().collect(),
            origins,
            moved: a.moved.union(&b.moved).copied().collect(),
            partial_moves: a.partial_moves.union(&b.partial_moves).cloned().collect(),
            resources: a.resources.union(&b.resources).copied().collect(),
            resource_fields: a
                .resource_fields
                .union(&b.resource_fields)
                .cloned()
                .collect(),
            temporaries: a
                .temporaries
                .iter()
                .chain(&b.temporaries)
                .map(|(n, t)| (*n, t.clone()))
                .collect(),
            closure_origins,
            terminated: a.terminated && b.terminated,
        }
    }
    pub fn closure(
        &mut self,
        e: &Expr,
        params: &[ClosureParam],
        body: &Expr,
        expected: Option<&Ty>,
    ) -> Ty {
        let (expects, ret) = if let Some(Ty::Fn { params, ret, .. }) = expected {
            (params.clone(), *ret.clone())
        } else {
            (vec![], self.infer.fresh())
        };
        if let Some(Ty::Fn { params: ps, .. }) = expected {
            self.arity(ps.len(), params.len(), e.span);
        }
        self.specification_entry_expr(body);
        let saved = self.begin_closure(e);
        let mut pts = vec![];
        for (n, p) in params.iter().enumerate() {
            let t =
                p.ty.as_ref()
                    .map(|t| self.type_node(t))
                    .or_else(|| expects.get(n).cloned())
                    .unwrap_or_else(|| self.infer.fresh());
            // @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — the callable's checked modes also govern its parameter bindings
            let mode = match expected {
                Some(Ty::Fn { param_modes, .. }) => {
                    param_modes.get(n).copied().unwrap_or(ParamMode::Default)
                }
                _ => ParamMode::Default,
            };
            let binding = self.bind(
                &p.name,
                DefKind::Param,
                t.clone(),
                mode == ParamMode::Inout,
                Some(mode),
            );
            if mode == ParamMode::Read && self.handle_bearing(&t) {
                self.flow.read.insert(binding);
                self.tables.read_bindings.insert(binding);
            }
            if mode == ParamMode::Own && self.accountable(&t) {
                self.register_resource(binding, &t);
            }
            self.record(p.id, &t);
            pts.push(t);
        }
        self.ret = ret.clone();
        self.async_ok = false;
        let t = if ret == Ty::Unit {
            self.discard_expr(body)
        } else {
            self.expr(body, Some(&ret))
        };
        if ret != Ty::Unit {
            self.consume(body, &t);
            self.escape_closure(body);
        }
        let effects = self.end_closure(e, saved);
        Ty::Fn {
            is_async: false,
            params: pts,
            ret: Box::new(self.infer.resolve(&ret)),
            effects,
            param_modes: if let Some(Ty::Fn { param_modes, .. }) = expected {
                param_modes.clone()
            } else {
                vec![]
            },
            uses: self.closure_authority(e.id),
        }
    }
    pub fn async_block(&mut self, e: &Expr, b: &Block) -> Ty {
        let saved = self.begin_closure(e);
        self.async_ok = true;
        let ret = self.infer.fresh();
        self.ret = ret.clone();
        let t = self.block(b, Some(&ret));
        let _effects = self.end_closure(e, saved);
        self.builtin_ty("Future", vec![t])
    }
    fn begin_closure(&mut self, e: &Expr) -> ClosureSaved {
        let outer = self
            .scopes
            .iter()
            .flat_map(|s| s.values().copied())
            .collect();
        self.capture_stack.push((outer, HashSet::new()));
        self.scopes.push(HashMap::new());
        let mut info = builtins::info(DefKind::Fn, &format!("closure#{}", e.id.0), self.current);
        info.node = Some(e.id);
        info.span = Some(e.span);
        info.is_pub = false;
        let d = self.tables.add_def(info);
        self.closure_functions.insert(e.id, d);
        self.state(d, ItemState::Complete);
        let saved = ClosureSaved {
            current: self.current,
            ret: self.ret.clone(),
            async_ok: self.async_ok,
            flow: self.flow.clone(),
            loops: std::mem::take(&mut self.loops),
            await_barrier: self.await_barrier,
            closing_self: self.closing_self,
        };
        self.current = Some(d);
        self.await_barrier = 0;
        self.closing_self = None;
        self.flow = Flow {
            result_views: saved.flow.result_views.clone(),
            read: saved.flow.read.clone(),
            origins: saved.flow.origins.clone(),
            closure_origins: saved.flow.closure_origins.clone(),
            ..Flow::default()
        };
        saved
    }
    fn end_closure(&mut self, e: &Expr, saved: ClosureSaved) -> EffectSet {
        self.discard_temporaries(&HashSet::new(), e.span);
        self.check_live_resources(e.span);
        let d = self.current;
        let effects = d
            .and_then(|d| self.direct.get(&d))
            .cloned()
            .unwrap_or_default();
        if let Some(d) = d {
            self.tables.fn_sigs.insert(
                d,
                FnSig {
                    def: d,
                    is_async: self.async_ok,
                    generics: vec![],
                    self_mode: None,
                    params: vec![],
                    ret: self.ret.clone(),
                    effects: effects.clone(),
                    effects_declared: false,
                    uses: vec![],
                    uses_declared: false,
                },
            );
        }
        self.current = saved.current;
        self.ret = saved.ret;
        self.async_ok = saved.async_ok;
        self.loops = saved.loops;
        self.await_barrier = saved.await_barrier;
        self.closing_self = saved.closing_self;
        self.flow = saved.flow;
        self.scopes.pop();
        let (_, captures) = self.capture_stack.pop().unwrap_or_default();
        let mut captures = captures.into_iter().collect::<Vec<_>>();
        captures.sort();
        let captured_sources = captures
            .iter()
            .flat_map(|d| {
                self.flow
                    .closure_origins
                    .get(d)
                    .into_iter()
                    .flatten()
                    .copied()
            })
            .collect();
        self.read_captures.insert(
            e.id,
            captures
                .iter()
                .copied()
                .filter(|d| self.flow.read.contains(d))
                .collect(),
        );
        self.captured_closures.insert(e.id, captured_sources);
        let captures = captures
            .into_iter()
            .map(|d| {
                self.use_def(d, e.span);
                let ty = self.tables.def_types.get(&d).cloned().unwrap_or(Ty::Error);
                if self.accountable(&ty) {
                    self.unsupported(
                        e.span,
                        "closure capture of a resource owner; capture a Handle instead",
                    );
                }
                let mode = if self.borrowed_callback(d).is_some()
                    || matches!(ty, Ty::View { .. })
                    || (self.tables.def(d).param_mode == Some(ParamMode::Default)
                        && !self.copyable(&ty))
                {
                    CaptureMode::View
                } else if self.copyable(&ty) {
                    CaptureMode::Copy
                } else {
                    self.check_update_borrow(d, &[], e.span);
                    self.flow.moved.insert(d);
                    self.move_resource_place(d, &[]);
                    CaptureMode::Move
                };
                (d, mode)
            })
            .collect();
        self.tables.closures.insert(
            e.id,
            ClosureInfo {
                captures,
                escaping: false,
                effects: effects.clone(),
            },
        );
        effects
    }
    pub fn bind_closure(&mut self, d: DefId, e: &Expr) {
        let sources = self
            .closure_origin(e)
            .map(|n| self.closure_leaves(n))
            .unwrap_or_default();
        self.bind_access(d, e);
        self.flow.closure_origins.insert(d, sources.clone());
        // Declaration queries summarize assignments; checking uses the flow snapshot at each read.
        let all = self.closure_origins.entry(d).or_default();
        all.extend(sources);
        all.sort();
        all.dedup();
    }
    pub fn closure_origin(&self, e: &Expr) -> Option<NodeId> {
        (self.tables.closures.contains_key(&e.id) || self.closure_sources.contains_key(&e.id))
            .then_some(e.id)
    }
    pub fn closure_leaves(&self, origin: NodeId) -> Vec<NodeId> {
        self.closure_sources
            .get(&origin)
            .cloned()
            .unwrap_or_else(|| vec![origin])
    }
    pub fn record_closure_sources(&mut self, e: &Expr) {
        fn block_origin(c: &Checker<'_>, b: &Block) -> Option<NodeId> {
            match &b.stmts.last()?.kind {
                StmtKind::Expr(e) => c.closure_origin(e),
                StmtKind::Provide { body, .. } | StmtKind::Region { body, .. } => {
                    block_origin(c, body)
                }
                _ => None,
            }
        }
        let origins = match &e.kind {
            ExprKind::Path(_) => self
                .place_def(e)
                .and_then(|d| self.flow.closure_origins.get(&d).cloned())
                .unwrap_or_default(),
            ExprKind::Block(b) => block_origin(self, b).into_iter().collect::<Vec<_>>(),
            ExprKind::If { then, else_, .. } => block_origin(self, then)
                .into_iter()
                .chain(else_.as_ref().and_then(|e| self.closure_origin(e)))
                .collect(),
            ExprKind::Match { arms, .. } => arms
                .iter()
                .filter_map(|a| self.closure_origin(&a.body))
                .collect(),
            ExprKind::MethodCall {
                receiver, method, ..
            } if method.name == "clone" => self.closure_origin(receiver).into_iter().collect(),
            _ => vec![],
        };
        let mut sources = origins
            .into_iter()
            .flat_map(|n| self.closure_leaves(n))
            .collect::<Vec<_>>();
        sources.sort();
        sources.dedup();
        if !sources.is_empty() {
            self.closure_sources.insert(e.id, sources);
        }
    }
    pub fn escape_block_result(&mut self, b: &Block) {
        if let Some(s) = b.stmts.last() {
            match &s.kind {
                StmtKind::Expr(e) => self.escape_closure(e),
                StmtKind::Provide { body, .. } | StmtKind::Region { body, .. } => {
                    self.escape_block_result(body)
                }
                _ => {}
            }
        }
    }
    pub fn check_capture_regions(&mut self, e: &Expr, destination: Option<DefId>) {
        if let Some(origin) = self.closure_origin(e) {
            self.capture_regions(origin, destination, e.span, &mut HashSet::new());
        }
    }
    fn capture_regions(
        &mut self,
        origin: NodeId,
        destination: Option<DefId>,
        span: Span,
        seen: &mut HashSet<NodeId>,
    ) {
        for node in self.closure_leaves(origin) {
            if !seen.insert(node) {
                continue;
            }
            let captures = self
                .tables
                .closures
                .get(&node)
                .map(|c| c.captures.clone())
                .unwrap_or_default();
            for (d, _) in captures {
                if let Some(ty) = self.tables.def_types.get(&d).cloned() {
                    self.escape_region(&ty, destination, span);
                }
            }
            for origin in self
                .captured_closures
                .get(&node)
                .cloned()
                .unwrap_or_default()
            {
                self.capture_regions(origin, destination, span, seen);
            }
        }
    }
    pub fn check_region_result(&mut self, b: &Block) {
        if let Some(s) = b.stmts.last() {
            match &s.kind {
                StmtKind::Expr(e) => self.check_capture_regions(e, None),
                StmtKind::Provide { body, .. } | StmtKind::Region { body, .. } => {
                    self.check_region_result(body)
                }
                _ => {}
            }
        }
    }
    pub fn escape_closure(&mut self, e: &Expr) {
        self.check_read_escape(e);
        self.check_callable_erasure(e);
        if let Some(d) = self
            .place_def(e)
            .filter(|d| self.borrowed_callback(*d).is_some())
        {
            self.callback_escape(d, e.span);
            return;
        }
        match &e.kind {
            ExprKind::Block(b) => {
                self.escape_block_result(b);
                return;
            }
            ExprKind::If { then, else_, .. } => {
                self.escape_block_result(then);
                if let Some(e) = else_ {
                    self.escape_closure(e);
                }
                return;
            }
            ExprKind::Match { arms, .. } => {
                for arm in arms {
                    self.escape_closure(&arm.body);
                }
                return;
            }
            _ => {}
        }
        if let ExprKind::Tuple(es) | ExprKind::List(es) = &e.kind {
            for e in es {
                self.escape_closure(e);
            }
        }
        if let Some(n) = self.closure_origin(e) {
            self.escape_origin(n, e.span, &mut HashSet::new());
        }
    }
    pub fn escape_live_closures(&mut self, span: Span) {
        // @ref LLP 0001.002#83-borrows-are-second-class-the-one-rule — suspension also retains every alternative's captures
        let mut origins = self
            .scopes
            .iter()
            .flat_map(|scope| scope.values())
            .filter(|d| !self.flow.moved.contains(d))
            .flat_map(|d| {
                self.flow
                    .closure_origins
                    .get(d)
                    .into_iter()
                    .flatten()
                    .copied()
            })
            .collect::<Vec<_>>();
        origins.sort();
        origins.dedup();
        let mut seen = HashSet::new();
        for origin in origins {
            self.escape_origin(origin, span, &mut seen);
        }
    }
    fn escape_origin(&mut self, origin: NodeId, span: Span, seen: &mut HashSet<NodeId>) {
        for n in self.closure_leaves(origin) {
            if !seen.insert(n) || !self.checked_escapes.insert((n, span)) {
                continue;
            }
            let captures = self
                .tables
                .closures
                .get(&n)
                .map(|c| c.captures.clone())
                .unwrap_or_default();
            if let Some(c) = self.tables.closures.get_mut(&n) {
                c.escaping = true;
            }
            for (d, mode) in captures {
                if self.read_captures.get(&n).is_some_and(|ds| ds.contains(&d)) {
                    self.error(
                        "E_READ_ESCAPE",
                        span,
                        format!(
                            "escaping closure captures read binding {}",
                            self.tables.def(d).name
                        ),
                    );
                }
                if self.borrowed_callback(d).is_some() {
                    self.callback_escape(d, span);
                } else if mode == CaptureMode::View {
                    self.error("E_CLOSURE_CAPTURES_VIEW", span, format!("escaping closure captures view {}; clone, share, or pass as a parameter", self.tables.def(d).name));
                }
                if let Some(t) = self.tables.def_types.get(&d).cloned() {
                    self.escape_region(&t, None, span);
                }
            }
            for nested in self.captured_closures.get(&n).cloned().unwrap_or_default() {
                self.escape_origin(nested, span, seen);
            }
        }
    }
}
struct ClosureSaved {
    current: Option<DefId>,
    ret: Ty,
    async_ok: bool,
    flow: Flow,
    loops: Vec<crate::check::Loop>,
    await_barrier: usize,
    closing_self: Option<DefId>,
}
fn collect_regions(t: &Ty, out: &mut Vec<DefId>) {
    if let Ty::Region { region, .. } = t {
        out.push(*region);
    }
    map_ty(t, &mut |t| {
        collect_regions(t, out);
        t.clone()
    });
}

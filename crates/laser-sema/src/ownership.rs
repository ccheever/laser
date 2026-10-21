//! Cheap ownership and containment checks; unsupported analyses are explicit.
//! @ref LLP 0001.002#85-legal-combinations — storage containment matrix
use crate::{
    builtins,
    check::{Checker, Flow},
    infer::{map_ty, substitute},
    tables::*,
    types::*,
};
use laser_core::{NodeId, Span};
use laser_syntax::ast::*;
use std::collections::{HashMap, HashSet};
impl Checker<'_> {
    pub fn capability(&self, t: &Ty) -> bool {
        matches!(self.adt_name(t), Some("Caps" | "Clock" | "Net" | "Console"))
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
                    let found = args.iter().any(|t| visit(c, t, seen))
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
                Ty::Region { inner, .. } => visit(c, inner, seen),
                _ => false,
            }
        }
        visit(self, t, &mut HashSet::new())
    }
    pub fn copyable(&self, t: &Ty) -> bool {
        match t {
            Ty::Bool
            | Ty::Int(_)
            | Ty::Float(_)
            | Ty::Str
            | Ty::Bytes
            | Ty::Unit
            | Ty::Never
            | Ty::Error => true,
            Ty::Adt { def, .. } => {
                matches!(
                    self.tables.def(*def).form,
                    Some(Form::Object | Form::Frozen)
                ) || matches!(self.adt_name(t), Some("Handle" | "Range"))
                    || self.capability(t)
            }
            Ty::Region { .. } | Ty::View { .. } => true,
            _ => false,
        }
    }
    pub fn require_trait(&mut self, t: &Ty, name: &str, span: Span) {
        let t = self.infer.resolve(t);
        if !self.has_trait(&t, name, &mut HashSet::new()) {
            self.error(
                "E_MISSING_BOUND",
                span,
                format!("{} requires trait bound {name}", self.show(&t)),
            );
        }
    }
    fn has_trait(&self, t: &Ty, name: &str, visited: &mut HashSet<(DefId, String)>) -> bool {
        if matches!(t, Ty::Error | Ty::Infer(_) | Ty::Never) {
            return true;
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
            Ty::Bool | Ty::Int(_) | Ty::Float(_) | Ty::Str | Ty::Bytes | Ty::Unit => true,
            Ty::Tuple(ts) => ts.iter().all(|t| self.has_trait(t, name, visited)),
            Ty::Region { inner, .. } => self.has_trait(inner, name, visited),
            Ty::Adt { def, args } => {
                let info = self.tables.def(*def);
                let builtin = info.span.is_none();
                if self.capability(t) || info.kind == DefKind::Resource {
                    return matches!(name, "Debug") || (name == "Clone" && self.capability(t));
                }
                if !builtin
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
                let good = if builtin {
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
                    && matches!(d.kind, DefKind::Record | DefKind::Enum | DefKind::Resource)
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
            for (_, ts) in self.tables.variants.get(&d).into_iter().flatten() {
                fields.extend(ts.iter().cloned().map(|t| (String::new(), t)));
            }
            for (_, t) in fields {
                self.storable(&t, span, frozen);
            }
            if let Some(ty) = self.tables.def_types.get(&d).cloned() {
                for name in self.tables.derives.get(&d).cloned().unwrap_or_default() {
                    self.require_trait(&ty, &name, span);
                }
            }
        }
        self.current = None;
    }
    pub fn storable(&mut self, t: &Ty, span: Span, frozen: bool) {
        let mut problems = HashSet::new();
        self.containment(t, frozen, &mut HashSet::new(), &mut problems);
        for (code, msg) in [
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
    pub fn use_def(&mut self, d: DefId, span: Span) {
        if self.flow.moved.contains(&d) {
            self.error(
                "E_USE_AFTER_MOVE",
                span,
                format!("{} was moved", self.tables.def(d).name),
            );
        }
        for (outer, captured) in &mut self.capture_stack {
            if outer.contains(&d) {
                captured.insert(d);
            }
        }
    }
    pub fn consume(&mut self, e: &Expr, t: &Ty) {
        let t = self.infer.resolve(t);
        if self.copyable(&t) {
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
            if self.tables.def(d).param_mode == Some(ParamMode::Default) {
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
            self.flow.resources.remove(&d);
        }
        self.tables.moves.insert(e.id);
    }
    pub fn mutable_place(&mut self, e: &Expr, t: &Ty) {
        let mut allowed = false;
        if let Some(d) = self.place_def(e) {
            allowed = self.tables.def(d).mutable
                || self.tables.def(d).param_mode == Some(ParamMode::Inout);
        }
        if let ExprKind::Field { base, .. } | ExprKind::Index { base, .. } = &e.kind {
            if let Some(Ty::Adt { def, .. }) = self.tables.ty(base.id) {
                allowed |= self.tables.def(*def).form == Some(Form::Object);
            }
        }
        if !allowed && !t.is_error() {
            self.error(
                "E_ASSIGN_IMMUTABLE",
                e.span,
                "assignment/inout requires let mut, an inout parameter, or an object place",
            );
        }
    }
    pub fn check_live_resources(&mut self, span: Span) {
        let mut ds = self.flow.resources.iter().copied().collect::<Vec<_>>();
        ds.sort();
        for d in ds {
            self.error(
                "E_RESOURCE_UNCLOSED",
                span,
                format!(
                    "resource {} is not closed on this path",
                    self.tables.def(d).name
                ),
            );
        }
        self.flow.resources.clear();
    }
    pub fn merge_flow(&self, a: &Flow, b: &Flow) -> Flow {
        if a.terminated && !b.terminated {
            return b.clone();
        }
        if b.terminated && !a.terminated {
            return a.clone();
        }
        Flow {
            moved: a.moved.union(&b.moved).copied().collect(),
            resources: a.resources.union(&b.resources).copied().collect(),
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
        let saved = self.begin_closure(e);
        let mut pts = vec![];
        for (n, p) in params.iter().enumerate() {
            let t =
                p.ty.as_ref()
                    .map(|t| self.type_node(t))
                    .or_else(|| expects.get(n).cloned())
                    .unwrap_or_else(|| self.infer.fresh());
            self.bind(
                &p.name,
                DefKind::Param,
                t.clone(),
                false,
                Some(ParamMode::Default),
            );
            self.record(p.id, &t);
            pts.push(t);
        }
        self.ret = ret.clone();
        self.async_ok = false;
        let t = self.expr(body, Some(&ret));
        self.consume(body, &t);
        let effects = self.end_closure(e, saved);
        Ty::Fn {
            is_async: false,
            params: pts,
            ret: Box::new(self.infer.resolve(&ret)),
            effects,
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
        };
        self.current = Some(d);
        self.flow = Flow::default();
        saved
    }
    fn end_closure(&mut self, e: &Expr, saved: ClosureSaved) -> EffectSet {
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
        self.flow = saved.flow;
        self.scopes.pop();
        let (_, captures) = self.capture_stack.pop().unwrap_or_default();
        let mut captures = captures.into_iter().collect::<Vec<_>>();
        captures.sort();
        let captures = captures
            .into_iter()
            .map(|d| {
                let ty = self.tables.def_types.get(&d).cloned().unwrap_or(Ty::Error);
                if self.accountable(&ty) {
                    self.unsupported(
                        e.span,
                        "closure capture of a resource owner; capture a Handle instead",
                    );
                }
                let mode = if matches!(ty, Ty::View { .. })
                    || self.tables.def(d).param_mode == Some(ParamMode::Default)
                {
                    CaptureMode::View
                } else if self.copyable(&ty) {
                    CaptureMode::Copy
                } else {
                    self.flow.moved.insert(d);
                    self.flow.resources.remove(&d);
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
    pub fn closure_origin(&self, e: &Expr) -> Option<NodeId> {
        if self.tables.closures.contains_key(&e.id) {
            Some(e.id)
        } else {
            self.place_def(e)
                .and_then(|d| self.closure_origins.get(&d).copied())
        }
    }
    pub fn escape_closure(&mut self, e: &Expr) {
        if let ExprKind::Tuple(es) | ExprKind::List(es) = &e.kind {
            for e in es {
                self.escape_closure(e);
            }
        }
        if let Some(n) = self.closure_origin(e) {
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
                if mode == CaptureMode::View {
                    self.error("E_CLOSURE_CAPTURES_VIEW",e.span,format!("escaping closure captures view {}; clone, share, or pass as a parameter",self.tables.def(d).name));
                }
                if let Some(t) = self.tables.def_types.get(&d).cloned() {
                    self.escape_region(&t, None, e.span);
                }
            }
        } else if self
            .tables
            .ty(e.id)
            .is_some_and(|t| matches!(t, Ty::Fn { .. }))
            && self
                .place_def(e)
                .is_some_and(|d| self.tables.def(d).kind != DefKind::Fn)
        {
            self.unsupported(e.span, "general-closure-escape");
        }
    }
}
struct ClosureSaved {
    current: Option<DefId>,
    ret: Ty,
    async_ok: bool,
    flow: Flow,
    loops: Vec<crate::check::Loop>,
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

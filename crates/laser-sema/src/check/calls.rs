use crate::{
    check::{CallEdge, Checker},
    infer::substitute,
    tables::*,
    types::*,
};
use laser_core::Span;
use laser_syntax::ast::*;
use std::collections::{HashMap, HashSet};
impl Checker<'_> {
    pub fn sig_ty(&self, sig: &FnSig) -> Ty {
        Ty::Fn {
            is_async: sig.is_async,
            params: sig.params.iter().map(|(_, _, t)| t.clone()).collect(),
            ret: Box::new(sig.ret.clone()),
            effects: sig.effects.clone(),
            param_modes: sig.params.iter().map(|(_, m, _)| *m).collect(),
            uses: Some(sig.uses.clone()),
        }
    }
    pub fn instantiate(&mut self, d: DefId, path: &Path) -> (HashMap<DefId, Ty>, FnSig) {
        let mut sig = self.tables.fn_sigs.get(&d).cloned().unwrap_or(FnSig {
            def: d,
            is_async: false,
            generics: vec![],
            self_mode: None,
            params: vec![],
            ret: Ty::Error,
            effects: EffectSet::empty(),
            effects_declared: false,
            uses: vec![],
            uses_declared: false,
        });
        if sig.ret == Ty::SelfTy && sig.self_mode.is_none() && self.tables.def(d).name == "default"
        {
            if let Some(first) = path.segments.first() {
                let ty = if let Some(primitive) = crate::builtins::primitive(&first.name.name) {
                    primitive
                } else if let Some(owner) = self.lookup(&first.name.name) {
                    self.instantiate_adt(owner, path, None).0
                } else {
                    Ty::Error
                };
                self.require_trait(&ty, "Default", path.span);
                sig.ret = ty;
                return (HashMap::new(), sig);
            }
        }
        let explicit = path
            .segments
            .iter()
            .flat_map(|s| s.args.iter())
            .map(|t| self.type_node(t))
            .collect::<Vec<_>>();
        if !explicit.is_empty() && explicit.len() != sig.generics.len() {
            self.error(
                "E_ARITY",
                path.span,
                format!(
                    "expected {} generic arguments, found {}",
                    sig.generics.len(),
                    explicit.len()
                ),
            );
        }
        let vars = sig
            .generics
            .iter()
            .enumerate()
            .map(|(n, d)| {
                (
                    *d,
                    explicit
                        .get(n)
                        .cloned()
                        .unwrap_or_else(|| self.infer.fresh()),
                )
            })
            .collect::<HashMap<_, _>>();
        for (_, _, t) in &mut sig.params {
            *t = substitute(t, &vars);
        }
        sig.ret = substitute(&sig.ret, &vars);
        (vars, sig)
    }
    pub fn instantiate_adt(
        &mut self,
        d: DefId,
        path: &Path,
        expected: Option<&Ty>,
    ) -> (Ty, HashMap<DefId, Ty>) {
        let gs = self.tables.generics.get(&d).cloned().unwrap_or_default();
        let explicit = path
            .segments
            .iter()
            .flat_map(|s| s.args.iter())
            .map(|t| self.type_node(t))
            .collect::<Vec<_>>();
        let expected = if let Some(Ty::Adt { def, args }) = expected {
            if *def == d { args.clone() } else { vec![] }
        } else {
            vec![]
        };
        if !explicit.is_empty() && explicit.len() != gs.len() {
            self.error(
                "E_ARITY",
                path.span,
                format!(
                    "expected {} type arguments, found {}",
                    gs.len(),
                    explicit.len()
                ),
            );
        }
        let ts = gs
            .iter()
            .enumerate()
            .map(|(i, _)| {
                explicit
                    .get(i)
                    .or_else(|| expected.get(i))
                    .cloned()
                    .unwrap_or_else(|| self.infer.fresh())
            })
            .collect::<Vec<_>>();
        let vars = gs.into_iter().zip(ts.iter().cloned()).collect();
        (Ty::adt(d, ts), vars)
    }
    pub fn call(&mut self, e: &Expr, callee: &Expr, args: &[Expr], expected: Option<&Ty>) -> Ty {
        if let ExprKind::Path(path) = &callee.kind {
            if path.segments.len() == 1 && path.segments[0].name.name == "old" {
                return self.contract_snapshot(e, args);
            }
            if path.segments.len() == 2 {
                if let Some(owner) = self.lookup(&path.segments[0].name.name) {
                    if let Some(ty) = self.generated_conversion_call(e, owner, path, args, expected)
                    {
                        return ty;
                    }
                }
            }
            if let Some(d) = self.resolve_path(path) {
                self.tables.resolutions.insert(callee.id, Res::Def(d));
                if self.tables.def(d).kind == DefKind::Fn {
                    let (vars, sig) = self.instantiate(d, path);
                    let ty = self.sig_ty(&sig);
                    self.record(callee.id, &ty);
                    return self.apply_call(e, &sig, &vars, None, args, expected);
                }
                if self.tables.def(d).kind == DefKind::Variant {
                    let parent = self.tables.def(d).parent.unwrap_or(d);
                    let (ret, vars) = self.instantiate_adt(parent, path, expected);
                    let fields = self.tables.fields.get(&d).cloned().unwrap_or_default();
                    self.arity(fields.len(), args.len(), e.span);
                    for (n, a) in args.iter().enumerate() {
                        let want = fields.get(n).map(|(_, t)| substitute(t, &vars));
                        let t = self.expr(a, want.as_ref());
                        self.consume(a, &t);
                        self.storable(&strip_region(&t), a.span, false);
                        self.escape_closure(a);
                    }
                    let ct = Ty::Fn {
                        is_async: false,
                        params: fields.iter().map(|(_, t)| substitute(t, &vars)).collect(),
                        ret: Box::new(ret.clone()),
                        effects: EffectSet::empty(),
                        param_modes: vec![],
                        uses: None,
                    };
                    self.record(callee.id, &ct);
                    self.tables.resolutions.insert(e.id, Res::Def(d));
                    return self.infer.resolve(&ret);
                }
            } else {
                for a in args {
                    self.expr(a, None);
                }
                return Ty::Error;
            }
        }
        let ty = self.expr(callee, None);
        // Known function items retain their signatures. Direct closure calls still
        // require a separate purity rule; unresolved targets are refused at finish.
        if (self.ghost_context || self.clause_context)
            && let super::specification::Target::Functions(targets) =
                self.specification_target(callee.id)
            && targets
                .iter()
                .any(|d| self.closure_functions.values().any(|closure| closure == d))
        {
            self.unsupported(
                e.span,
                if self.ghost_context {
                    "indirect call inside ghost code"
                } else {
                    "indirect call inside specification clause"
                },
            );
        }
        self.latent_call(callee);
        self.function_value_call(e, callee.id, &ty, args, expected)
    }
    pub fn method_call(
        &mut self,
        e: &Expr,
        receiver: &Expr,
        name: &Ident,
        type_args: &[Type],
        args: &[Expr],
        expected: Option<&Ty>,
    ) -> Ty {
        // A parser may represent `Type.method()` as a method call rather than
        // an associated path; both share the same resolved function identity.
        if let ExprKind::Path(p) = &receiver.kind {
            if let Some(first) = p.segments.first() {
                if let Some(owner) = self.lookup(&first.name.name) {
                    let mut path = p.clone();
                    path.segments.push(PathSegment {
                        name: name.clone(),
                        args: type_args.to_vec(),
                    });
                    if let Some(ty) =
                        self.generated_conversion_call(e, owner, &path, args, expected)
                    {
                        return ty;
                    }
                }
                let nominal = self.lookup(&first.name.name).is_some_and(|d| {
                    matches!(
                        self.tables.def(d).kind,
                        DefKind::Record
                            | DefKind::Enum
                            | DefKind::Builtin
                            | DefKind::Resource
                            | DefKind::Newtype
                            | DefKind::Refinement
                    )
                });
                if nominal
                    || (self.lookup(&first.name.name).is_none()
                        && crate::builtins::primitive(&first.name.name).is_some())
                {
                    let mut p = p.clone();
                    p.segments.push(PathSegment {
                        name: name.clone(),
                        args: type_args.to_vec(),
                    });
                    if let Some(d) = self.resolve_path(&p) {
                        if self.tables.fn_sigs.contains_key(&d) {
                            let (vars, sig) = self.instantiate(d, &p);
                            self.tables.methods.insert(
                                e.id,
                                MethodRes {
                                    fn_def: d,
                                    generic_args: sig
                                        .generics
                                        .iter()
                                        .filter_map(|d| vars.get(d).cloned())
                                        .collect(),
                                    frozen_depth: 0,
                                    self_mode: sig.self_mode,
                                },
                            );
                            return self.apply_call(e, &sig, &vars, None, args, expected);
                        }
                    }
                    for a in args {
                        self.expr(a, None);
                    }
                    return Ty::Error;
                }
            }
        }
        let receiver_ty = self.expr(receiver, None);
        let receiver_ty = self.infer.resolve(&receiver_ty);
        let plain = if let Ty::Region { inner, .. } = &receiver_ty {
            *inner.clone()
        } else {
            receiver_ty.clone()
        };
        if let Ty::Adt { def, .. } = &plain {
            if self
                .tables
                .fields
                .get(def)
                .is_some_and(|fs| fs.iter().any(|(n, _)| n == &name.name))
            {
                let ty = self.field(&plain, &name.name, name.span);
                if matches!(ty, Ty::Fn { .. }) {
                    self.record(name.id, &ty);
                    return self.function_value_call(e, name.id, &ty, args, expected);
                }
            }
        }
        // @ref LLP 0001.002#5-expressions-and-statements — select the nearest receiver before checking arguments
        let mut layers = vec![(&plain, None)];
        let mut payload = &plain;
        while let Ty::Adt { args, .. } = payload {
            let wrapper: Option<&'static str> = match self.adt_name(payload) {
                Some("Frozen") => Some("Frozen"),
                Some("Handle") => Some("Handle"),
                _ => None,
            };
            if wrapper != Some("Frozen") && !(layers.len() == 1 && wrapper == Some("Handle")) {
                break;
            }
            let Some(inner) = args.first() else { break };
            layers.push((inner, wrapper));
            payload = inner;
            if wrapper == Some("Handle") {
                break;
            }
        }
        let mut candidates = self
            .tables
            .method_receivers
            .iter()
            .filter(|(d, _)| self.tables.def(**d).name == name.name)
            .filter_map(|(d, template)| {
                let trait_name = self.tables.def(*d).parent.and_then(|p| {
                    let info = self.tables.def(p);
                    (info.kind == DefKind::Trait).then(|| info.name.clone())
                });
                layers
                    .iter()
                    .enumerate()
                    .find_map(|(depth, (actual, forwarded))| {
                        let mut subst = HashMap::new();
                        if (depth == 0 && *template == Ty::SelfTy && trait_name.is_some())
                            || receiver_match(template, actual, &mut subst)
                        {
                            Some((
                                *d,
                                template.clone(),
                                subst,
                                depth,
                                *forwarded,
                                trait_name.clone(),
                            ))
                        } else {
                            None
                        }
                    })
            })
            .collect::<Vec<_>>();
        candidates.sort_by_key(|(d, t, _, depth, _, _)| {
            (
                *depth,
                if matches!(t,Ty::Adt{args,..} if args.iter().any(|t|!matches!(t,Ty::Param(_)))) {
                    0
                } else if *t == Ty::SelfTy {
                    2
                } else {
                    1
                },
                *d,
            )
        });
        for (d, template, mut subst, depth, forwarded, trait_name) in candidates {
            if template == Ty::SelfTy && trait_name.is_some() {
                self.require_trait(&plain, trait_name.as_deref().unwrap_or(""), name.span);
            }
            let Some(mut sig) = self.tables.fn_sigs.get(&d).cloned() else {
                continue;
            };
            if self.tables.def(d).span.is_some() && !self.tables.def(d).is_pub {
                let mut owner = self.tables.def(d).parent;
                while let Some(parent) = owner {
                    if self.tables.def(parent).kind == DefKind::Module {
                        if parent != self.module {
                            self.error(
                                "E_PRIVATE_ITEM",
                                name.span,
                                format!("method {} is private", name.name),
                            );
                        }
                        break;
                    }
                    owner = self.tables.def(parent).parent;
                }
            }
            if forwarded.is_some()
                && !matches!(sig.self_mode, Some(ParamMode::Default | ParamMode::Read))
            {
                self.unsupported(e.span, "own/inout method through Frozen or Handle");
                return Ty::Error;
            }
            let extra = sig
                .generics
                .iter()
                .filter(|d| !subst.contains_key(d))
                .copied()
                .collect::<Vec<_>>();
            if !type_args.is_empty() && type_args.len() != extra.len() {
                self.arity(extra.len(), type_args.len(), e.span);
            }
            for (n, g) in extra.iter().enumerate() {
                let t = type_args
                    .get(n)
                    .map(|t| self.type_node(t))
                    .unwrap_or_else(|| self.infer.fresh());
                subst.insert(*g, t);
            }
            for (_, _, t) in &mut sig.params {
                *t = replace_self(&substitute(t, &subst), &plain);
            }
            sig.ret = replace_self(&substitute(&sig.ret, &subst), &plain);
            if forwarded.as_deref() == Some("Handle") {
                sig.ret =
                    self.builtin_ty("Result", vec![sig.ret, self.builtin_ty("Closed", vec![])]);
            }
            let ty = self.apply_call(
                e,
                &sig,
                &subst,
                Some((receiver, &receiver_ty)),
                args,
                expected,
            );
            self.tables.methods.insert(
                e.id,
                MethodRes {
                    fn_def: d,
                    generic_args: if trait_name.is_some() {
                        vec![plain.clone()]
                    } else {
                        sig.generics
                            .iter()
                            .filter_map(|d| subst.get(d).map(|t| self.infer.resolve(t)))
                            .collect()
                    },
                    frozen_depth: if forwarded == Some("Frozen") {
                        depth
                    } else {
                        0
                    },
                    self_mode: sig.self_mode,
                },
            );
            self.tables.resolutions.insert(name.id, Res::Def(d));
            return ty;
        }
        if name.name == "clone" {
            self.require_trait(&plain, "Clone", name.span);
            self.arity(0, args.len(), e.span);
            self.effect(Effect::Alloc);
            let method = self
                .tables
                .defs
                .iter()
                .enumerate()
                .find(|(_, d)| {
                    d.kind == DefKind::Fn
                        && d.name == "clone"
                        && d.parent.is_some_and(|p| self.tables.def(p).name == "Clone")
                })
                .map(|(i, _)| DefId(i as u32));
            if let Some(d) = method {
                self.tables.methods.insert(
                    e.id,
                    MethodRes {
                        fn_def: d,
                        generic_args: vec![plain.clone()],
                        frozen_depth: 0,
                        self_mode: Some(ParamMode::Default),
                    },
                );
            }
            return plain;
        }
        if name.name == "handle" && self.resource(&plain) {
            self.arity(0, args.len(), e.span);
            self.unsupported(
                e.span,
                "implicit resource handle method; declare an inherent handle method",
            );
            return Ty::Error;
        }
        for a in args {
            self.expr(a, None);
        }
        if !plain.is_error() {
            self.error(
                "E_NO_METHOD",
                name.span,
                format!("{} has no method {}", self.show(&plain), name.name),
            );
        }
        Ty::Error
    }
    fn view_argument(&mut self, e: &Expr, want: &Ty) -> Ty {
        let Ty::View { mutable, elem } = want else {
            return self.expr(e, Some(want));
        };
        let hint = if matches!(e.kind, ExprKind::List(_)) {
            Some(self.builtin_ty("List", vec![*elem.clone()]))
        } else {
            None
        };
        let ty = self.expr(e, hint.as_ref());
        let actual = match &ty {
            Ty::Adt { args, .. } if self.adt_name(&ty) == Some("List") => args.first().cloned(),
            Ty::Bytes if !mutable => Some(Ty::Int(IntKind::U8)),
            Ty::View {
                mutable: actual_mut,
                elem,
            } if !mutable || *actual_mut => Some(*elem.clone()),
            _ => None,
        };
        if let Some(actual) = actual {
            self.expect(&actual, elem, e.span);
            if *mutable {
                self.mutable_place(e, &ty);
            }
        } else {
            self.expect(&ty, want, e.span);
        }
        ty
    }
    pub(super) fn apply_call(
        &mut self,
        e: &Expr,
        sig: &FnSig,
        vars: &HashMap<DefId, Ty>,
        receiver: Option<(&Expr, &Ty)>,
        args: &[Expr],
        expected: Option<&Ty>,
    ) -> Ty {
        if self.ghost_context {
            if let Some(owner) = self.current {
                self.ghost_calls.push((owner, sig.def, e.span));
            }
        }
        if self.ghost_context || self.clause_context {
            let builtin = self.tables.def(sig.def).builtin.is_some();
            if (!builtin
                && sig.params.iter().any(|(_, m, t)| {
                    *m != ParamMode::Read && !super::specification::ghost_scalar(t)
                }))
                || (!builtin
                    && sig.self_mode.is_some_and(|m| m != ParamMode::Read)
                    && !self.tables.inferred_read_self.contains(&sig.def))
                || sig
                    .self_mode
                    .is_some_and(|m| matches!(m, ParamMode::Own | ParamMode::Inout))
                || sig
                    .params
                    .iter()
                    .any(|(_, m, _)| matches!(m, ParamMode::Own | ParamMode::Inout))
            {
                self.unsupported(
                    e.span,
                    if self.ghost_context {
                        "own/inout calls inside ghost code"
                    } else {
                        "own/inout calls inside specification clause"
                    },
                );
            }
        }
        let builtin = self.tables.def(sig.def).builtin.clone().unwrap_or_default();
        self.read_capability_transfer(sig.def, e.span);
        self.check_obligation_intrinsic(&builtin, receiver.map(|(_, t)| t), e.span);
        if builtin == "unresolved.close" {
            self.error(
                "E_RESOURCE_UNCLOSED",
                e.span,
                "Unresolved must be resolved, transferred, or accepted",
            );
        }
        if sig.self_mode.is_some() && receiver.is_none() {
            self.error("E_ARITY", e.span, "instance method requires a receiver");
        }
        if let Some((r, t)) = receiver {
            if builtin != "derive.clone" {
                self.check_read_argument(r, t, sig.self_mode.unwrap_or(ParamMode::Default), true);
            }
            match sig.self_mode {
                Some(ParamMode::Own) => self.consume(r, t),
                Some(ParamMode::Inout) => self.mutable_place(r, t),
                _ => {}
            }
        }
        let hidden = receiver.and_then(|(_, ty)| {
            let Ty::Adt { args: payload_args, .. } = ty else { return None };
            if self.adt_name(ty) != Some("Frozen")
                || !self.tables.method_receivers.get(&sig.def).is_some_and(|t| {
                    receiver_match(t, ty, &mut HashMap::new())
                })
            {
                return None;
            }
            let payload = payload_args.first()?;
            let name = &self.tables.def(sig.def).name;
            let mut candidates = self.tables.method_receivers.iter().filter_map(|(d, t)| {
                (self.tables.def(*d).name == *name
                    && receiver_match(t, payload, &mut HashMap::new()))
                    .then_some(*d)
            }).collect::<Vec<_>>();
            candidates.sort();
            candidates.first().map(|d| {
                let count = self.tables.fn_sigs[d].params.len();
                format!("Frozen.{name} expects {} arguments, found {}; {}.{name} expects {count} arguments but is hidden by Frozen.{name}", sig.params.len(), args.len(), self.show(payload))
            })
        });
        if args.len() != sig.params.len()
            && let Some(message) = hidden
        {
            self.error("E_ARITY", e.span, message);
        } else {
            self.arity(sig.params.len(), args.len(), e.span);
        }
        let result = if sig.is_async {
            self.builtin_ty("Future", vec![sig.ret.clone()])
        } else {
            sig.ret.clone()
        };
        if let Some(want) = expected {
            self.infer.unify(&result, want);
        }
        let mut callback_effects = EffectSet::empty();
        let mut effect_args: HashMap<DefId, EffectSet> = HashMap::new();
        let mut region_args = HashMap::new();
        let mut returned_origins = vec![];
        for (n, a) in args.iter().enumerate() {
            let want = sig.params.get(n).map(|(_, _, t)| self.infer.resolve(t));
            let ty = if builtin == "promote" {
                self.expr(a, None)
            } else if sig
                .params
                .get(n)
                .is_some_and(|(_, mode, _)| *mode == ParamMode::Default)
                && matches!(want, Some(Ty::View { .. }))
            {
                self.view_argument(a, want.as_ref().unwrap())
            } else if !builtin.is_empty()
                && matches!(&a.kind, ExprKind::Closure { .. })
                && matches!(&want, Some(Ty::Fn { .. }))
            {
                if let ExprKind::Closure { params, body } = &a.kind {
                    let ty = self.closure(a, params, body, want.as_ref());
                    self.record(a.id, &ty);
                    ty
                } else {
                    Ty::Error
                }
            } else {
                self.expr(a, want.as_ref())
            };
            if builtin == "int.try_from" && !matches!(ty, Ty::Int(_) | Ty::Float(_) | Ty::Error) {
                self.error(
                    "E_TYPE_MISMATCH",
                    a.span,
                    "integer try_from requires a numeric primitive",
                );
            }
            if builtin == "newtype.try_new"
                && n == 0
                && self
                    .tables
                    .def(sig.def)
                    .parent
                    .is_some_and(|d| self.tables.refinements.contains_key(&d))
                && self.contains_obligation(&ty)
            {
                self.error("E_RESOURCE_UNCLOSED", a.span, "a rejected refinement constructor can discard this obligation; use an ownership-preserving result");
            }
            if let Ty::Fn { effects, .. } = &ty {
                if !builtin.is_empty() {
                    callback_effects = callback_effects.union(effects);
                }
                if let Some(Ty::Fn {
                    effects: declared, ..
                }) = &want
                {
                    for v in &declared.vars {
                        effect_args.insert(*v, effects.clone());
                    }
                }
                self.latent_call(a);
            }
            if let Some((parameter, mode, declared)) = sig.params.get(n) {
                // @ref LLP 0001.018#32-lexical-structure-and-grammar — only a declared callback parameter promises no retention
                let original = self
                    .tables
                    .fn_sigs
                    .get(&sig.def)
                    .and_then(|s| s.params.get(n))
                    .map(|(_, _, ty)| ty)
                    .unwrap_or(declared);
                if (*mode == ParamMode::Own || !matches!(original, Ty::Fn { .. }))
                    && matches!(self.infer.resolve(&result), Ty::Fn { .. })
                {
                    if let Some(origin) = self.closure_origin(a) {
                        returned_origins.extend(self.closure_leaves(origin));
                    }
                }
                if *mode != ParamMode::Own
                    && !matches!(original, Ty::Fn { .. })
                    && self.closure_borrows(a)
                {
                    self.error("E_VIEW_STORED", a.span, "a borrowed callback requires a declared function parameter; a generic parameter may retain it");
                }
                self.check_read_argument(a, &ty, *mode, false);
                if self.adt_name(declared) == Some("Region") {
                    if let Some(actual) = self.place_def(a) {
                        region_args.insert(*parameter, actual);
                    }
                }
                match mode {
                    ParamMode::Own => {
                        self.consume(a, &ty);
                        self.escape_closure(a);
                    }
                    ParamMode::Inout => self.mutable_place(a, &ty),
                    _ => {}
                }
            }
            if matches!(builtin.as_str(), "scope.spawn" | "scope_handle.spawn") {
                self.latent_call(a);
            }
            self.check_obligation_argument(&builtin, n, &ty, a.span);
            if builtin == "list.zip" && n == 0 {
                if let Ty::Adt { args, .. } = self.infer.resolve(&ty) {
                    if let Some(elem) = args.first() {
                        self.require_trait(elem, "Clone", a.span);
                    }
                }
            }
            if builtin == "box.new" {
                self.object_field(&ty, a.span, false);
            }
            if builtin == "frozen.new" {
                self.storable(&ty, a.span, true);
            }
            if matches!(
                builtin.as_str(),
                "list.push" | "list.insert" | "map.insert" | "hashmap.insert" | "box.new"
            ) {
                self.storable(&ty, a.span, false);
                self.escape_closure(a);
            }
        }
        let mut bindings = vars.iter().collect::<Vec<_>>();
        if !returned_origins.is_empty() {
            returned_origins.sort();
            returned_origins.dedup();
            self.closure_sources.insert(e.id, returned_origins);
        }
        bindings.sort_by_key(|(d, _)| **d);
        for (g, t) in bindings {
            let t = self.infer.resolve(t);
            for bound in self.tables.bounds.get(g).cloned().unwrap_or_default() {
                self.require_trait(&t, &bound, e.span);
            }
        }
        if builtin == "caps.fake" && !self.test {
            self.error(
                "E_FORGED_CAPABILITY",
                e.span,
                "Caps.fake() is legal only in a test body",
            );
        }
        if matches!(
            builtin.as_str(),
            "trace.notify" | "trace.census" | "trace.value"
        ) && !self.test
        {
            if let Some(owner) = self.current {
                self.test_probes.push((owner, e.span, builtin.clone()));
            }
        }
        self.builtin_bounds(&builtin, receiver.map(|(_, t)| t), e.span);
        let specification = self.specification_call(e, sig.def, args);
        if let Some(d) = self.current {
            // Clause and ghost invocations are both roots and transitive edges.
            self.calls.entry(d).or_default().push(CallEdge {
                callee: sig.def,
                span: e.span,
                provided: self.provided.clone(),
                effect_args: effect_args.clone(),
                specification: Some(specification),
            });
            let effects = self.direct.entry(d).or_default();
            *effects = effects
                .union(&crate::effects::instantiate_row(&sig.effects, &effect_args))
                .union(&callback_effects);
        }
        self.tables.resolutions.insert(e.id, Res::Def(sig.def));
        if sig.is_async {
            let mut captures = vec![];
            let arguments = receiver
                .map(|(e, t)| (e, t.clone(), sig.self_mode.unwrap_or(ParamMode::Default)))
                .into_iter()
                .chain(args.iter().enumerate().map(|(n, arg)| {
                    (
                        arg,
                        self.tables.ty(arg.id).cloned().unwrap_or(Ty::Error),
                        sig.params
                            .get(n)
                            .map(|(_, mode, _)| *mode)
                            .unwrap_or(ParamMode::Default),
                    )
                }));
            for (arg, ty, mode) in arguments {
                if let Some(d) = self.place_def(arg) {
                    let capture = if self.copyable(&ty) && !matches!(ty, Ty::View { .. }) {
                        CaptureMode::Copy
                    } else if mode == ParamMode::Own {
                        CaptureMode::Move
                    } else {
                        CaptureMode::View
                    };
                    captures.push((d, capture));
                }
            }
            self.tables.closures.insert(
                e.id,
                ClosureInfo {
                    captures,
                    escaping: false,
                    effects: sig.effects.clone(),
                },
            );
        }
        if builtin == "promote" {
            if let Some(a) = args.first() {
                let t = self.tables.ty(a.id).cloned().unwrap_or(Ty::Error);
                let owned = strip_region(&t);
                self.infer.unify(&sig.ret, &owned);
                return owned;
            }
        }
        if builtin == "region.new" {
            if let Some((r, _)) = receiver {
                if let Some(region) = self.place_def(r) {
                    let inner = args
                        .first()
                        .and_then(|e| self.tables.ty(e.id))
                        .cloned()
                        .unwrap_or(Ty::Error);
                    if self.contains_resource_owner(&inner) {
                        self.error(
                            "E_RESOURCE_IN_REGION",
                            e.span,
                            "resource owner cannot be stored in a region",
                        );
                    }
                    return Ty::Region {
                        inner: Box::new(inner),
                        region,
                    };
                }
            }
        }
        self.lend_result(e, sig, receiver.map(|(r, _)| r), args);
        if builtin == "instance.spawn" {
            self.check_instance(e, sig, args);
        }
        let result = replace_regions(&result, &region_args);
        self.infer.resolve(&result)
    }
    fn builtin_bounds(&mut self, name: &str, receiver: Option<&Ty>, span: Span) {
        if let Some(Ty::View { elem, .. }) = receiver {
            if matches!(name, "view.get" | "view.to_list") {
                self.require_trait(elem, "Clone", span);
            }
        }
        let Some(Ty::Adt { args, .. }) = receiver else {
            return;
        };
        let bound = match name {
            "list.contains" | "list.index_of" | "set.contains" | "set.insert" | "set.remove" => {
                Some((0, "Eq"))
            }
            "list.sort" | "map.insert" | "map.remove" | "map.get" | "map.contains" => {
                Some((0, "Ord"))
            }
            "list.get" | "list.first" | "list.last" | "list.slice" | "list.find"
            | "list.filter" | "list.take" | "list.skip" | "list.enumerate" | "set.to_list"
            | "hashset.to_list" | "list.zip" => Some((0, "Clone")),
            _ => None,
        };
        if matches!(
            name,
            "map.get"
                | "hashmap.get"
                | "map.values"
                | "hashmap.values"
                | "map.entries"
                | "hashmap.entries"
        ) {
            if let Some(t) = args.get(1) {
                self.require_trait(t, "Clone", span);
            }
        }
        if matches!(
            name,
            "map.keys" | "hashmap.keys" | "map.entries" | "hashmap.entries"
        ) {
            if let Some(t) = args.first() {
                self.require_trait(t, "Clone", span);
            }
        }
        if let Some((n, bound)) = bound {
            if let Some(t) = args.get(n) {
                self.require_trait(t, bound, span);
            }
        }
    }
    pub fn latent_call(&mut self, e: &Expr) {
        let mut callees = self
            .closure_origin(e)
            .into_iter()
            .flat_map(|n| self.closure_leaves(n))
            .filter_map(|n| self.closure_functions.get(&n).copied())
            .collect::<Vec<_>>();
        if let Some(d) = self
            .place_def(e)
            .filter(|d| self.tables.def(*d).kind == DefKind::Fn)
        {
            callees.push(d);
        }
        callees.sort();
        callees.dedup();
        if let Some(caller) = self.current {
            for callee in callees {
                self.calls.entry(caller).or_default().push(CallEdge {
                    callee,
                    span: e.span,
                    provided: self.provided.clone(),
                    effect_args: HashMap::new(),
                    specification: None,
                });
            }
        }
    }
    pub fn arity(&mut self, want: usize, got: usize, span: Span) {
        if want != got {
            self.error(
                "E_ARITY",
                span,
                format!("expected {want} arguments, found {got}"),
            );
        }
    }
    pub fn record_expr(&mut self, path: &Path, fields: &[FieldInit], expected: Option<&Ty>) -> Ty {
        let Some(d) = self.resolve_path(path) else {
            for f in fields {
                if let Some(e) = &f.value {
                    self.expr(e, None);
                }
            }
            return Ty::Error;
        };
        let parent = if self.tables.def(d).kind == DefKind::Variant {
            self.tables.def(d).parent.unwrap_or(d)
        } else {
            d
        };
        if !matches!(
            self.tables.def(d).kind,
            DefKind::Record | DefKind::Variant | DefKind::Resource
        ) {
            self.error(
                "E_TYPE_MISMATCH",
                path.span,
                "record constructor requires a record or enum record variant",
            );
        }
        let (ty, vars) = self.instantiate_adt(parent, path, expected);
        let declared = self.tables.fields.get(&d).cloned().unwrap_or_default();
        let mut seen = HashSet::new();
        if self.capability(&ty) {
            self.error(
                "E_FORGED_CAPABILITY",
                path.span,
                "capabilities can only originate at main or Caps.fake() in a test",
            );
        }
        // @ref LLP 0007#build-8-streaming-input--2026-10-24 — P67: only Dir can mint an input resource; it is not a cloneable capability
        if self.tables.def(parent).builtin.as_deref() == Some("read_file") {
            self.error(
                "E_FORGED_CAPABILITY",
                path.span,
                "ReadFile can only originate at Dir.open_read",
            );
        }
        let frozen = self.tables.def(parent).form == Some(Form::Frozen);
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
                    format!(
                        "{} has no field {}",
                        self.tables.def(parent).name,
                        f.name.name
                    ),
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
            let t = self.expr(&value, want.as_ref());
            self.consume(&value, &t);
            self.storable(&t, f.span, frozen);
            if self.tables.def(parent).form == Some(Form::Object) {
                self.object_field(&t, f.span, false);
            }
            self.escape_closure(&value);
            self.record(f.id, &t);
        }
        for (name, _) in &declared {
            if !seen.contains(name) {
                self.error(
                    "E_MISSING_FIELD",
                    path.span,
                    format!("missing field {name} of {}", self.tables.def(parent).name),
                );
            }
        }
        if matches!(
            self.tables.def(parent).form,
            Some(Form::Object | Form::Frozen)
        ) {
            self.effect(Effect::Alloc);
        }
        self.infer.resolve(&ty)
    }
}
fn receiver_match(template: &Ty, actual: &Ty, vars: &mut HashMap<DefId, Ty>) -> bool {
    match (template, actual) {
        (Ty::Param(d), t) => {
            if let Some(old) = vars.get(d) {
                old == t
            } else {
                vars.insert(*d, t.clone());
                true
            }
        }
        (
            Ty::View {
                mutable: a,
                elem: aa,
            },
            Ty::View {
                mutable: b,
                elem: bb,
            },
        ) => (!a || *b) && receiver_match(aa, bb, vars),
        (Ty::Adt { def: a, args: aa }, Ty::Adt { def: b, args: bb }) => {
            a == b
                && aa.len() == bb.len()
                && aa.iter().zip(bb).all(|(a, b)| receiver_match(a, b, vars))
        }
        (a, b) => a == b,
    }
}
pub(crate) fn strip_region(ty: &Ty) -> Ty {
    if let Ty::Region { inner, .. } = ty {
        strip_region(inner)
    } else {
        crate::infer::map_ty(ty, &mut strip_region)
    }
}

fn replace_self(ty: &Ty, self_ty: &Ty) -> Ty {
    if *ty == Ty::SelfTy {
        self_ty.clone()
    } else {
        crate::infer::map_ty(ty, &mut |t| replace_self(t, self_ty))
    }
}

fn replace_regions(ty: &Ty, regions: &HashMap<DefId, DefId>) -> Ty {
    if let Ty::Region { inner, region } = ty {
        Ty::Region {
            inner: Box::new(replace_regions(inner, regions)),
            region: regions.get(region).copied().unwrap_or(*region),
        }
    } else {
        crate::infer::map_ty(ty, &mut |t| replace_regions(t, regions))
    }
}

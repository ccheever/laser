//! Declaration footprints survive body stubbing; captures narrow function values.
// @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — unknown is not empty
use super::Checker;
use crate::{infer::substitute, tables::*, types::*};
use laser_core::{NodeId, Span};
use laser_syntax::ast::*;
use std::collections::HashSet;

impl Footprint {
    pub(crate) fn include(&mut self, other: Self) {
        self.unknown |= other.unknown;
        self.capabilities.extend(other.capabilities);
        self.capabilities.sort();
        self.capabilities.dedup();
    }
}
impl Checker<'_> {
    pub fn read_capability_transfer(&mut self, callee: DefId, span: Span) {
        if let Some(owner) = self.current {
            let read = self
                .provided
                .iter()
                .filter(|name| {
                    self.lookup(name)
                        .is_some_and(|d| self.flow.read.contains(&d))
                })
                .cloned()
                .collect::<Vec<_>>();
            if !read.is_empty() {
                self.read_capability_transfers
                    .push((owner, callee, read, span));
            }
        }
    }
    pub fn finish_read_capability_transfers(&mut self) {
        // @ref LLP 0001.019#2-read-only-access-a-read-mode-enforced-by-what-the-scope-touched — implicit uses arguments have unrestricted capability contracts
        for (owner, callee, read, span) in self.read_capability_transfers.clone() {
            self.current = Some(owner);
            let uses = self
                .tables
                .fn_sigs
                .get(&callee)
                .map(|s| s.uses.clone())
                .unwrap_or_default();
            for cap in uses.iter().filter(|cap| read.contains(cap)) {
                self.error("E_READ_ESCAPE", span, format!("read capability {cap} cannot be passed through unrestricted uses; pass it to an explicit read parameter"));
            }
        }
    }
    pub fn footprint(&self, ty: &Ty, seen: &mut HashSet<DefId>) -> Footprint {
        let mut out = Footprint::default();
        match ty {
            Ty::Fn { uses, .. } => {
                out.unknown = uses.is_none();
                out.capabilities = uses.clone().unwrap_or_default();
            }
            Ty::Param(_) | Ty::SelfTy | Ty::Infer(_) => out.unknown = true,
            Ty::Tuple(ts) => {
                for t in ts {
                    out.include(self.footprint(t, seen));
                }
            }
            Ty::Array(_, t) | Ty::Region { inner: t, .. } | Ty::View { elem: t, .. } => {
                out.include(self.footprint(t, seen))
            }
            Ty::Adt { def, args } => {
                let cap = match self.tables.def(*def).name.as_str() {
                    "Clock" => Some("clock"),
                    "Net" | "HttpClient" => Some("net"),
                    "Console" => Some("console"),
                    "Random" => Some("random"),
                    "Env" => Some("env"),
                    "Args" => Some("args"),
                    "Fs" | "Dir" => Some("fs"),
                    "ReadFile" if self.tables.def(*def).builtin.as_deref() == Some("read_file") => {
                        Some("fs")
                    }
                    _ => None,
                };
                if let Some(cap) = cap {
                    out.capabilities.push(cap.into());
                    return out;
                }
                if !seen.insert(*def) {
                    return out;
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
                for (_, t) in self.tables.fields.get(def).into_iter().flatten() {
                    out.include(self.footprint(&substitute(t, &vars), seen));
                }
                for (_, ts) in self.tables.variants.get(def).into_iter().flatten() {
                    for t in ts {
                        out.include(self.footprint(&substitute(t, &vars), seen));
                    }
                }
                if let Some(t) = self.tables.newtype_inners.get(def) {
                    out.include(self.footprint(&substitute(t, &vars), seen));
                }
                for t in args {
                    out.include(self.footprint(t, seen));
                }
                seen.remove(def);
            }
            _ => {}
        }
        out
    }
    pub fn closure_authority(&self, node: NodeId) -> Option<Vec<String>> {
        let mut out = Footprint::default();
        if let Some(c) = self.tables.closures.get(&node) {
            for (d, _) in &c.captures {
                if let Some(t) = self.tables.def_types.get(d) {
                    out.include(self.footprint(t, &mut HashSet::new()));
                }
            }
        }
        (!out.unknown).then_some(out.capabilities)
    }
    // @ref LLP 0001.019#5-failure-isolation-a-child-instance-as-a-library-construct — no parent pointers cross the boundary
    pub fn check_instance(&mut self, e: &Expr, sig: &FnSig, args: &[Expr]) {
        let mut valid = true;
        for arg in args.iter().take(2) {
            let item = matches!(arg.kind, ExprKind::Path(_))
                && self
                    .place_def(arg)
                    .is_some_and(|d| self.tables.def(d).kind == DefKind::Fn);
            if !item {
                valid = false;
                self.error("E_OBJECT_ACROSS_INSTANCE",arg.span,"Instance.spawn requires function items for init and handle; closures and function-valued bindings may retain parent state");
            }
        }
        self.pending_instances
            .push((e.id, sig.ret.clone(), e.span, valid));
    }
    pub fn finish_instances(&mut self) {
        // @ref LLP 0001.019#5-failure-isolation-a-child-instance-as-a-library-construct — later body constraints can reveal forbidden message storage
        for (node, result, span, mut valid) in std::mem::take(&mut self.pending_instances) {
            let result = self.infer.resolve(&result);
            if let Ty::Adt { args: result, .. } = result {
                if let Some(Ty::Adt { args: messages, .. }) = result.first() {
                    for (name, ty) in ["Req", "Resp"].iter().zip(messages) {
                        if let Some(path) = self.forbidden_path(ty, name, true, &mut HashSet::new())
                        {
                            valid = false;
                            self.error("E_OBJECT_ACROSS_INSTANCE",span,format!("instance message {path} contains an object, view, resource, capability, function, or unresolved type; send handle-free data"));
                        }
                    }
                }
            }
            if valid {
                self.tables.recoverable.insert(node);
            }
        }
    }
    fn effect_summary(&self, row: &EffectSet) -> String {
        let mut names = row
            .effects
            .iter()
            .map(|e| e.name().to_owned())
            .chain(
                row.vars
                    .iter()
                    .map(|d| format!("+{}", self.tables.def(*d).name)),
            )
            .collect::<Vec<_>>();
        names.sort();
        names.dedup();
        names.join(",")
    }
    pub fn capture_names(&self, e: &Expr) -> Vec<String> {
        let origins = self
            .closure_origin(e)
            .map(|n| self.closure_leaves(n))
            .or_else(|| {
                self.place_def(e)
                    .and_then(|d| self.flow.closure_origins.get(&d).cloned())
            })
            .unwrap_or_else(|| vec![e.id]);
        let mut names = origins
            .iter()
            .flat_map(|n| {
                self.tables
                    .closures
                    .get(n)
                    .into_iter()
                    .flat_map(|c| &c.captures)
            })
            .filter(|(d, _)| {
                self.tables.def_types.get(d).is_some_and(|t| {
                    let f = self.footprint(t, &mut HashSet::new());
                    f.unknown || !f.capabilities.is_empty()
                })
            })
            .map(|(d, _)| self.tables.def(*d).name.clone())
            .collect::<Vec<_>>();
        names.sort();
        names.dedup();
        names
    }
    fn qualified_name(&self, d: DefId) -> String {
        let mut parts = vec![];
        let mut current = Some(d);
        while let Some(d) = current {
            let info = self.tables.def(d);
            if info.name != "prelude" && !info.name.is_empty() {
                parts.push(info.name.clone());
            }
            current = info.parent;
        }
        parts.reverse();
        parts.join(".")
    }
    fn interface_type(&self, t: &Ty) -> String {
        match t {
            Ty::Adt { def, args } => format!(
                "{}{}",
                self.qualified_name(*def),
                if args.is_empty() {
                    String::new()
                } else {
                    format!(
                        "<{}>",
                        args.iter()
                            .map(|t| self.interface_type(t))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                }
            ),
            Ty::Tuple(ts) => format!(
                "({})",
                ts.iter()
                    .map(|t| self.interface_type(t))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            Ty::Array(n, t) => format!("[{n}]{}", self.interface_type(t)),
            Ty::View { mutable, elem } => format!(
                "[]{}{}",
                if *mutable { "mut " } else { "" },
                self.interface_type(elem)
            ),
            Ty::Region { inner, region } => format!(
                "{} @{}",
                self.interface_type(inner),
                self.tables
                    .defs
                    .get(region.0 as usize)
                    .map(|i| i.name.as_str())
                    .unwrap_or("self")
            ),
            Ty::Fn {
                is_async,
                params,
                param_modes,
                ret,
                effects,
                uses,
            } => format!(
                "{}fn({})->{} ! {{{}}} uses {}",
                if *is_async { "async " } else { "" },
                params
                    .iter()
                    .enumerate()
                    .map(|(i, t)| format!(
                        "{:?} {}",
                        param_modes.get(i).copied().unwrap_or(ParamMode::Default),
                        self.interface_type(t)
                    ))
                    .collect::<Vec<_>>()
                    .join(","),
                self.interface_type(ret),
                self.effect_summary(effects),
                uses.as_ref()
                    .map(|u| {
                        let mut u = u.clone();
                        u.sort();
                        format!("{{{}}}", u.join(","))
                    })
                    .unwrap_or("unknown".into())
            ),
            _ => self.show(t),
        }
    }
    pub fn finish_interfaces(&mut self) {
        for i in 0..self.tables.defs.len() {
            let d = DefId(i as u32);
            if let Some(t) = self.tables.def_types.get(&d) {
                self.tables
                    .footprints
                    .insert(d, self.footprint(t, &mut HashSet::new()));
            }
        }
        let signatures = self.tables.fn_sigs.clone();
        for (d, sig) in signatures {
            let mut uses = sig.uses.clone();
            uses.sort();
            uses.dedup();
            let mut authority = Footprint {
                capabilities: uses.clone(),
                unknown: false,
            };
            let mut handle_safe = sig
                .params
                .iter()
                .all(|(_, m, t)| *m == ParamMode::Read || !self.handle_bearing(t));
            for (_, _, t) in &sig.params {
                authority.include(self.footprint(t, &mut HashSet::new()));
            }
            authority.include(self.footprint(&sig.ret, &mut HashSet::new()));
            if let Some(t) = self.tables.method_receivers.get(&d) {
                authority.include(self.footprint(t, &mut HashSet::new()));
                handle_safe &= sig.self_mode == Some(ParamMode::Read) || !self.handle_bearing(t);
            }
            let mutable_capture = self
                .closure_functions
                .iter()
                .filter(|(_, owner)| self.tables.def(**owner).parent == Some(d))
                .any(|(node, _)| {
                    self.tables.closures.get(node).is_some_and(|c| {
                        c.captures.iter().any(|(v, _)| {
                            self.tables.def(*v).mutable
                                || self
                                    .tables
                                    .def_types
                                    .get(v)
                                    .is_some_and(|t| self.handle_bearing(t))
                        })
                    })
                });
            self.tables.purity.insert(
                d,
                handle_safe
                    && sig.effects.effects.is_empty()
                    && sig.effects.vars.is_empty()
                    && !mutable_capture
                    && !authority.unknown
                    && authority.capabilities.is_empty(),
            );
            self.tables.footprints.insert(d, authority.clone());
            let bounds = sig
                .generics
                .iter()
                .map(|g| {
                    format!(
                        "{}:{}",
                        self.tables.def(*g).name,
                        self.tables
                            .bounds
                            .get(g)
                            .cloned()
                            .unwrap_or_default()
                            .join("+")
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            let signature = format!(
                "{}<{}>({})->{}",
                self.qualified_name(d),
                bounds,
                sig.params
                    .iter()
                    .map(|(_, _, t)| self.interface_type(t))
                    .collect::<Vec<_>>()
                    .join(","),
                self.interface_type(&sig.ret)
            );
            let origin = self
                .tables
                .view_origins
                .get(&d)
                .map(|o| {
                    format!(
                        "@{}",
                        o.parameter
                            .map(|i| self.tables.def(sig.params[i].0).name.clone())
                            .unwrap_or("self".into())
                    )
                })
                .unwrap_or_else(|| {
                    if matches!(sig.ret, Ty::Region { .. }) {
                        "region".into()
                    } else {
                        "owned".into()
                    }
                });
            self.tables.summaries.insert(
                d,
                InterfaceSummary {
                    types_and_bounds: signature,
                    effects: self.effect_summary(&sig.effects),
                    requirements: format!(
                        "creates_managed_storage={}; restrictions=[]; foreign=[]",
                        sig.effects.contains(Effect::Alloc)
                    ),
                    ownership_and_access: format!(
                        "self={:?}; params={:?}; result={origin}",
                        sig.self_mode,
                        sig.params.iter().map(|(_, m, _)| m).collect::<Vec<_>>()
                    ),
                    callback_retention: sig
                        .params
                        .iter()
                        .filter(|(_, _, t)| matches!(t, Ty::Fn { .. }))
                        .map(|(p, m, _)| {
                            format!(
                                "{}={}",
                                self.tables.def(*p).name,
                                if *m == ParamMode::Own {
                                    "retained"
                                } else {
                                    "borrowed"
                                }
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(","),
                    authority: format!("uses={:?}; footprint={:?}", uses, authority),
                    obligations: if self.accountable(&sig.ret) {
                        "close or discharge result".into()
                    } else if matches!(self.adt_name(&sig.ret), Some("Result" | "Option")) {
                        "use result".into()
                    } else {
                        "none".into()
                    },
                },
            );
        }
        for i in 0..self.tables.defs.len() {
            let d = DefId(i as u32);
            let info = self.tables.def(d);
            if self.tables.summaries.contains_key(&d)
                || (!info.is_pub
                    && !matches!(
                        info.kind,
                        DefKind::Record
                            | DefKind::Enum
                            | DefKind::Trait
                            | DefKind::Resource
                            | DefKind::Newtype
                            | DefKind::Refinement
                            | DefKind::Const
                    ))
            {
                continue;
            }
            let fields = self.tables.fields.get(&d).cloned().unwrap_or_default();
            let variants = self.tables.variants.get(&d).cloned().unwrap_or_default();
            let mut methods = self
                .tables
                .fn_sigs
                .iter()
                .filter(|(md, _)| self.tables.def(**md).parent == Some(d))
                .map(|(md, s)| {
                    format!(
                        "{}:{}; self={:?}; effects={}; uses={:?}",
                        self.tables.def(*md).name,
                        self.interface_type(&self.sig_ty(s)),
                        s.self_mode,
                        self.effect_summary(&s.effects),
                        s.uses
                    )
                })
                .collect::<Vec<_>>();
            methods.sort();
            let mut derives = self.tables.derives.get(&d).cloned().unwrap_or_default();
            derives.sort();
            let bounds = self
                .tables
                .generics
                .get(&d)
                .into_iter()
                .flatten()
                .map(|g| {
                    let mut bs = self.tables.bounds.get(g).cloned().unwrap_or_default();
                    bs.sort();
                    format!("{}:{}", self.tables.def(*g).name, bs.join("+"))
                })
                .collect::<Vec<_>>()
                .join(",");
            let declared = self
                .tables
                .def_types
                .get(&d)
                .map(|t| self.interface_type(t))
                .unwrap_or_default();
            self.tables.summaries.insert(
                d,
                InterfaceSummary {
                    types_and_bounds: format!(
                        "{} {:?} fields=[{}] variants=[{}] generics=[{bounds}] derives={derives:?} methods={methods:?} declared={declared}",
                        self.qualified_name(d),
                        info.form,
                        fields
                            .iter()
                            .map(|(n, t)| format!("{n}:{}", self.interface_type(t)))
                            .collect::<Vec<_>>()
                            .join(","),
                        variants
                            .iter()
                            .map(|(v, ts)| format!(
                                "{}({})",
                                self.tables.def(*v).name,
                                ts.iter()
                                    .map(|t| self.interface_type(t))
                                    .collect::<Vec<_>>()
                                    .join(",")
                            ))
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                    effects: "none".into(),
                    requirements: format!("creates_managed_storage={}; restrictions=[]; foreign=[]",matches!(info.form,Some(Form::Object|Form::Frozen))),
                    ownership_and_access: format!("{:?}", info.form),
                    callback_retention: "declared field types".into(),
                    authority: format!(
                        "{:?}",
                        self.tables.footprints.get(&d).cloned().unwrap_or_default()
                    ),
                    obligations: if info.kind == DefKind::Resource {
                        "close"
                    } else {
                        "none"
                    }
                    .into(),
                },
            );
        }
    }
}

//! Declaration footprints survive body stubbing; captures narrow function values.
// @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — unknown is not empty
use super::Checker;
use crate::{infer::substitute, tables::*, types::*};
use laser_core::NodeId;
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
                    "Fs" | "Dir" => Some("fs"),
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
        for arg in args.iter().take(2) {
            let item = matches!(arg.kind, ExprKind::Path(_))
                && self
                    .place_def(arg)
                    .is_some_and(|d| self.tables.def(d).kind == DefKind::Fn);
            if !item {
                self.error("E_OBJECT_ACROSS_INSTANCE",arg.span,"Instance.spawn requires function items for init and handle; closures and function-valued bindings may retain parent state");
            }
        }
        let result = self.infer.resolve(&sig.ret);
        if let Ty::Adt { args: result, .. } = result {
            if let Some(Ty::Adt { args: messages, .. }) = result.first() {
                for (name, ty) in ["Req", "Resp"].iter().zip(messages) {
                    if let Some(path) = self.forbidden_path(ty, name, true, &mut HashSet::new()) {
                        self.error("E_OBJECT_ACROSS_INSTANCE",e.span,format!("instance message {path} contains an object, view, resource, capability, or function; send handle-free data"));
                    }
                }
            }
        }
        self.tables.recoverable.insert(e.id);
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
            let mut authority = Footprint {
                capabilities: sig.uses.clone(),
                unknown: false,
            };
            let mut handle_safe = sig
                .params
                .iter()
                .all(|(_, m, t)| *m == ParamMode::Read || !self.handle_bearing(t));
            for (_, _, t) in &sig.params {
                authority.include(self.footprint(t, &mut HashSet::new()));
            }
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
            if !self.tables.def(d).is_pub {
                continue;
            }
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
                self.tables.def(d).name,
                bounds,
                sig.params
                    .iter()
                    .map(|(_, _, t)| self.show(t))
                    .collect::<Vec<_>>()
                    .join(","),
                self.show(&sig.ret)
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
                    effects: format!("{:?}", sig.effects),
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
                    authority: format!("uses={:?}; footprint={:?}", sig.uses, authority),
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
            if !info.is_pub || self.tables.summaries.contains_key(&d) {
                continue;
            }
            let fields = self.tables.fields.get(&d).cloned().unwrap_or_default();
            let variants = self.tables.variants.get(&d).cloned().unwrap_or_default();
            self.tables.summaries.insert(
                d,
                InterfaceSummary {
                    types_and_bounds: format!(
                        "{} {:?} fields=[{}] variants=[{}]",
                        info.name,
                        info.form,
                        fields
                            .iter()
                            .map(|(n, t)| format!("{n}:{}", self.show(t)))
                            .collect::<Vec<_>>()
                            .join(","),
                        variants
                            .iter()
                            .map(|(v, ts)| format!(
                                "{}({})",
                                self.tables.def(*v).name,
                                ts.iter()
                                    .map(|t| self.show(t))
                                    .collect::<Vec<_>>()
                                    .join(",")
                            ))
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                    effects: "none".into(),
                    requirements: "creates_managed_storage=false; restrictions=[]; foreign=[]"
                        .into(),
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

//! Closed trait adapters retain the receiver and its declared authority.
// @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — receiver authority cannot be erased
use crate::{builtins, check::Checker, tables::*, types::*};
use laser_syntax::ast::*;
use std::collections::HashSet;

impl Checker<'_> {
    pub fn trait_signature(&mut self, d: DefId, t: &TraitDecl, span: laser_core::Span) {
        if !t.generics.is_empty() || !t.supertraits.is_empty() || t.items.iter().any(|m|!matches!(m,TraitItem::Fn(Item {kind:ItemKind::Fn(f),..}) if f.self_param.is_some()&&f.generics.is_empty())) {
            self.unsupported(span,"trait adapter with generics, associated types, supertraits, or a method without self");return;
        }
        let old = self.self_ty.replace(Ty::SelfTy);
        for m in &t.items {
            if let TraitItem::Fn(m) = m {
                self.declare(m, d);
                self.signature(m, false);
            }
        }
        self.self_ty = old;
        let receiver_dependent = self
            .tables
            .fn_sigs
            .iter()
            .filter(|(m, _)| self.tables.def(**m).parent == Some(d))
            .any(|(_, sig)| {
                let ty = self.sig_ty(sig);
                replace_self(&ty, &Ty::Error) != ty
            });
        if receiver_dependent {
            // @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — a shared record needs receiver-independent argument and result contracts
            self.unsupported(span, "trait adapter with Self in an argument or result; the fixed Fns record cannot vary by receiver");
            return;
        }
        let mut info = builtins::info(DefKind::Record, "Fns", Some(d));
        info.form = Some(Form::Value);
        info.is_pub = self.tables.def(d).is_pub;
        let fns = self.tables.add_def(info);
        self.members.entry(d).or_default().insert("Fns".into(), fns);
        self.tables.def_types.insert(fns, Ty::adt(fns, vec![]));
        self.tables.generics.insert(fns, vec![]);
        self.trait_records.insert(d, fns);
    }
    pub fn finish_adapters(&mut self) {
        // Generated constructors are parented on the trait too. Freeze the source
        // requirements before creating any constructor for any implementation.
        let requirements = self
            .trait_records
            .keys()
            .map(|trait_| {
                let mut methods = self
                    .tables
                    .fn_sigs
                    .keys()
                    .copied()
                    .filter(|d| {
                        self.tables.def(*d).parent == Some(*trait_)
                            && !self.tables.generated_bodies.contains_key(d)
                    })
                    .collect::<Vec<_>>();
                methods.sort();
                (*trait_, methods)
            })
            .collect::<std::collections::HashMap<_, _>>();
        for (trait_, receiver, methods, span) in self.trait_impls.clone() {
            let Some(fns) = self.trait_records.get(&trait_).copied() else {
                continue;
            };
            if self.contains_resource_owner(&receiver) {
                self.unsupported(
                    span,
                    "trait adapter retaining a resource owner; capture a Handle instead",
                );
            }
            let mut fields = vec![];
            let mut chosen = vec![];
            for &required in &requirements[&trait_] {
                let name = self.tables.def(required).name.clone();
                let Some(method) = methods
                    .iter()
                    .copied()
                    .find(|d| self.tables.def(*d).name == name)
                else {
                    self.error(
                        "E_NO_METHOD",
                        span,
                        format!("impl lacks trait method {name}"),
                    );
                    continue;
                };
                let requirement = self.tables.fn_sigs[&required].clone();
                // An adapter exposes a declaration boundary. A private implementation
                // inherits omitted contracts from the trait instead of exporting body inference.
                let signature = self.tables.fn_sigs.get_mut(&method).unwrap();
                if !signature.effects_declared {
                    signature.effects = requirement.effects.clone();
                    signature.effects_declared = true;
                }
                if !signature.uses_declared {
                    signature.uses = requirement.uses.clone();
                    signature.uses_declared = true;
                }
                let signature = signature.clone();
                if matches!(signature.ret, Ty::View { .. }) {
                    self.unsupported(
                        span,
                        "trait adapter method returning a view of its retained receiver",
                    );
                }
                if !signature.generics.is_empty() {
                    self.unsupported(span, "generic impl in a trait adapter");
                }
                if !(requirement.self_mode == Some(ParamMode::Read)
                    && signature.self_mode == Some(ParamMode::Default)
                    && !self.handle_bearing(&receiver))
                    && signature.self_mode != requirement.self_mode
                    && !(requirement.self_mode == Some(ParamMode::Default)
                        && signature.self_mode == Some(ParamMode::Read))
                {
                    self.error(
                        "E_TYPE_MISMATCH",
                        span,
                        format!("impl receiver mode for {name} does not satisfy the trait"),
                    );
                }
                // Self may occur in argument/results as well as the receiver.
                let required_type = replace_self(&self.sig_ty(&requirement), &receiver);
                let method_type = self.sig_ty(&signature);
                self.expect(&method_type, &required_type, span);
                let mut footprint = self.footprint(&receiver, &mut HashSet::new());
                footprint.include(Footprint {
                    capabilities: signature.uses.clone(),
                    unknown: false,
                });
                // @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — every receiver shares the trait's callable contract
                let mut ty = required_type;
                if let Ty::Fn { uses, .. } = &mut ty {
                    *uses = (!footprint.unknown).then_some(footprint.capabilities);
                }
                fields.push((name.clone(), ty));
                chosen.push((name, method));
            }
            // One nominal Fns record supports all implementations. Its declared field
            // bounds conservatively join receiver footprints; constructors retain exact methods.
            let old = self.tables.fields.get(&fns).cloned().unwrap_or_default();
            for (n, ty) in &mut fields {
                if let Some((_, old_ty)) = old.iter().find(|(old, _)| old == n) {
                    if let (Ty::Fn { uses: a, .. }, Ty::Fn { uses: b, .. }) = (ty, old_ty) {
                        *a = crate::infer::authority_union(a, b);
                    }
                }
            }
            self.tables.fields.insert(fns, fields.clone());
            let constructor = self.generated_function(
                trait_,
                "of",
                None,
                vec![("x".into(), ParamMode::Own, receiver.clone())],
                Ty::adt(fns, vec![]),
            );
            let mut uses = chosen
                .iter()
                .flat_map(|(_, m)| self.tables.fn_sigs[m].uses.iter().cloned())
                .collect::<Vec<_>>();
            uses.sort();
            uses.dedup();
            self.tables.fn_sigs.get_mut(&constructor).unwrap().uses = uses;
            self.tables
                .trait_adapters
                .insert((trait_, receiver.clone()), constructor);
            self.tables.generated_bodies.insert(
                constructor,
                GeneratedBody::TraitAdapter {
                    receiver: receiver.clone(),
                    methods: chosen.clone(),
                },
            );
            let forwarding = chosen
                .iter()
                .map(|(name, method)| {
                    let sig = &self.tables.fn_sigs[method];
                    let args = sig
                        .params
                        .iter()
                        .enumerate()
                        .map(|(i, _)| format!("p{i}"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("{name}: |{args}| x.{name}({args})")
                })
                .collect::<Vec<_>>()
                .join(", ");
            let rendering = format!(
                "value type {}.Fns = {{ {} }}\nimpl {} {{ fn of(own x: {}) -> {}.Fns {{ {}.Fns {{ {forwarding} }} }} }}",
                self.tables.def(trait_).name,
                fields
                    .iter()
                    .map(|(n, t)| format!("{n}: {}", self.show(t)))
                    .collect::<Vec<_>>()
                    .join(", "),
                self.tables.def(trait_).name,
                self.show(&receiver),
                self.tables.def(trait_).name,
                self.tables.def(trait_).name
            );
            self.tables
                .expansions
                .entry(trait_)
                .or_default()
                .push(rendering);
        }
    }
    pub fn generated_conversion_call(
        &mut self,
        e: &Expr,
        owner: DefId,
        path: &Path,
        args: &[Expr],
        expected: Option<&Ty>,
    ) -> Option<Ty> {
        let name = path.segments.last()?.name.name.as_str();
        if !matches!(name, "from" | "of") {
            return None;
        }
        let generated = if name == "of" {
            self.trait_records.contains_key(&owner)
        } else {
            self.tables
                .from_impls
                .keys()
                .any(|(_, t)| matches!(t,Ty::Adt {def,..} if *def==owner))
        };
        if name == "from"
            && self.tables.projections.contains_key(&owner)
            && self
                .tables
                .generics
                .get(&owner)
                .is_some_and(|gs| !gs.is_empty())
        {
            return None;
        }
        if !generated {
            return None;
        }
        self.arity(1, args.len(), e.span);
        let arg = args.first()?;
        let source = self.expr(arg, None);
        // @ref LLP 0001.019#3-data-shaping-two-generated-declaration-forms-and-one-derive — generated calls instantiate declarations like ordinary generic calls
        let (target, _) = self.instantiate_adt(owner, path, expected);
        if name == "from" {
            if let Some(want) = expected {
                self.expect(&target, want, e.span);
            }
        }
        let method = if name == "of" {
            self.tables
                .trait_adapters
                .get(&(owner, source.clone()))
                .copied()
        } else {
            self.derived_from(&source, &target, e.span)
        };
        let Some(method) = method else {
            self.error(
                "E_TYPE_MISMATCH",
                e.span,
                format!("no generated {name} for {}", self.show(&source)),
            );
            return Some(Ty::Error);
        };
        self.consume(arg, &source);
        self.check_read_escape(arg);
        self.tables.resolutions.insert(e.id, Res::Def(method));
        self.tables.methods.insert(
            e.id,
            MethodRes {
                fn_def: method,
                generic_args: if let Ty::Adt { args, .. } = &target {
                    args.clone()
                } else {
                    vec![]
                },
                frozen_depth: 0,
                self_mode: None,
            },
        );
        let signature = self.tables.fn_sigs[&method].clone();
        self.record_generated_call(method, e.span);
        let ret = if name == "from" {
            target
        } else {
            signature.ret
        };
        Some(self.infer.resolve(&ret))
    }
}
fn replace_self(ty: &Ty, receiver: &Ty) -> Ty {
    if *ty == Ty::SelfTy {
        receiver.clone()
    } else {
        crate::infer::map_ty(ty, &mut |t| replace_self(t, receiver))
    }
}

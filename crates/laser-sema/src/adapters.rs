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
        for (trait_, receiver, methods, span) in self.trait_impls.clone() {
            let Some(fns) = self.trait_records.get(&trait_).copied() else {
                continue;
            };
            let mut fields = vec![];
            let mut chosen = vec![];
            let mut requirements = self
                .tables
                .fn_sigs
                .keys()
                .copied()
                .filter(|d| self.tables.def(*d).parent == Some(trait_))
                .collect::<Vec<_>>();
            requirements.sort();
            for required in requirements {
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
                let signature = self.tables.fn_sigs[&method].clone();
                let requirement = self.tables.fn_sigs[&required].clone();
                // Self may occur in argument/results as well as the receiver.
                let required_type = replace_self(&self.sig_ty(&requirement), &receiver);
                let method_type = self.sig_ty(&signature);
                self.expect(&method_type, &required_type, span);
                let mut footprint = self.footprint(&receiver, &mut HashSet::new());
                footprint.include(Footprint {
                    capabilities: signature.uses.clone(),
                    unknown: false,
                });
                let mut ty = self.sig_ty(&signature);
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
            self.tables
                .trait_adapters
                .insert((trait_, receiver.clone()), constructor);
            self.tables.generated_bodies.insert(
                constructor,
                GeneratedBody::TraitAdapter {
                    receiver: receiver.clone(),
                    methods: chosen,
                },
            );
            let rendering = format!(
                "value type {}.Fns = {{ {} }}\nimpl {} {{ fn of(own x: {}) -> {}.Fns {{ /* retain x; forward each method */ }} }}",
                self.tables.def(trait_).name,
                fields
                    .iter()
                    .map(|(n, t)| format!("{n}: {}", self.show(t)))
                    .collect::<Vec<_>>()
                    .join(", "),
                self.tables.def(trait_).name,
                self.show(&receiver),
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
        name: &str,
        args: &[Expr],
    ) -> Option<Ty> {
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
        if !generated {
            return None;
        }
        self.arity(1, args.len(), e.span);
        let arg = args.first()?;
        let source = self.expr(arg, None);
        let target = self
            .tables
            .def_types
            .get(&owner)
            .cloned()
            .unwrap_or(Ty::Error);
        let method = if name == "of" {
            self.tables.trait_adapters.get(&(owner, source.clone()))
        } else {
            self.tables.from_impls.get(&(source.clone(), target))
        }
        .copied();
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
                generic_args: vec![],
                self_mode: None,
            },
        );
        let ret = self.tables.fn_sigs[&method].ret.clone();
        Some(ret)
    }
}
fn replace_self(ty: &Ty, receiver: &Ty) -> Ty {
    if *ty == Ty::SelfTy {
        receiver.clone()
    } else {
        crate::infer::map_ty(ty, &mut |t| replace_self(t, receiver))
    }
}

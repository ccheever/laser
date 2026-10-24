//! Bounded declaration expansion: each selected field is resolved once.
// @ref LLP 0001.019#3-data-shaping-two-generated-declaration-forms-and-one-derive — generated nominal items, never structural conversion
use crate::{builtins, check::Checker, infer::substitute, tables::*, types::*};
use laser_core::{NodeId, Span};
use laser_syntax::ast::*;
use std::collections::HashSet;

impl Checker<'_> {
    pub fn shape(&mut self, d: DefId, source: &Path, fields: &[ShapeField], patch: bool) {
        self.pending_shapes
            .insert(d, (source.clone(), fields.to_vec(), patch));
    }
    pub fn finish_shapes(&mut self) {
        let mut keys = self.pending_shapes.keys().copied().collect::<Vec<_>>();
        keys.sort();
        for d in keys {
            self.expand_shape(d, &mut HashSet::new());
        }
        let mut enums = self
            .tables
            .derives
            .iter()
            .filter(|(d, n)| {
                self.tables.def(**d).kind == DefKind::Enum && n.iter().any(|n| n == "From")
            })
            .map(|(d, _)| *d)
            .collect::<Vec<_>>();
        enums.sort();
        for d in enums {
            self.derive_from(d);
        }
    }
    fn expand_shape(&mut self, d: DefId, active: &mut HashSet<DefId>) {
        let Some((path, fields, patch)) = self.pending_shapes.get(&d).cloned() else {
            return;
        };
        if !active.insert(d) {
            self.error(
                "E_TYPE_MISMATCH",
                path.span,
                "cyclic projection declaration",
            );
            self.pending_shapes.remove(&d);
            return;
        }
        let old_module = self.module;
        self.module = self.tables.def(d).parent.unwrap_or(self.module);
        self.generic_scope(d);
        let source = self.type_node(&Type {
            id: path.id,
            span: path.span,
            kind: TypeKind::Path(path.clone()),
        });
        let Ty::Adt {
            def: source_def,
            args,
        } = source.clone()
        else {
            self.scopes.pop();
            self.module = old_module;
            self.pending_shapes.remove(&d);
            return;
        };
        self.expand_shape(source_def, active);
        let valid = self.tables.def(source_def).kind == DefKind::Record
            && matches!(
                self.tables.def(source_def).form,
                Some(Form::Value | Form::Frozen)
            )
            && matches!(self.tables.def(d).form, Some(Form::Value | Form::Frozen));
        if !valid {
            self.error(
                "E_TYPE_MISMATCH",
                path.span,
                "projections and patches require value or frozen records",
            );
        }
        let vars = self
            .tables
            .generics
            .get(&source_def)
            .into_iter()
            .flatten()
            .copied()
            .zip(args)
            .collect();
        let source_fields = self
            .tables
            .fields
            .get(&source_def)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|(n, t)| (n, substitute(&t, &vars)))
            .collect::<std::collections::HashMap<_, _>>();
        let mut generated = vec![];
        let mut selected = vec![];
        let mut names = HashSet::new();
        for f in fields {
            if !names.insert(f.name.name.clone()) {
                self.error(
                    "E_DUPLICATE_DEFINITION",
                    f.span,
                    format!("duplicate selected field {}", f.name.name),
                );
                continue;
            }
            let mut original = f.name.name.clone();
            let mut conversion = None;
            let mut ty = source_fields.get(&original).cloned();
            if let Some(target) = &f.target {
                if let Some(t) = source_fields.get(&target.name) {
                    original = target.name.clone();
                    ty = Some(t.clone());
                } else if let (Some(input), Some(nested)) = (ty.clone(), self.lookup(&target.name))
                {
                    self.expand_shape(nested, active);
                    if self.tables.projections.get(&nested) == Some(&input) {
                        let output = self
                            .tables
                            .def_types
                            .get(&nested)
                            .cloned()
                            .unwrap_or(Ty::Error);
                        conversion = self
                            .tables
                            .from_impls
                            .get(&(input, output.clone()))
                            .copied();
                        ty = Some(output);
                    } else {
                        ty = None;
                    }
                } else {
                    ty = None;
                }
            }
            let Some(mut ty) = ty else {
                self.error("E_UNRESOLVED_NAME",f.span,"selection must name a source field, a field rename, or a declared projection of the selected field's type");
                continue;
            };
            if patch {
                ty = self.builtin_ty("Patch", vec![ty]);
            }
            let fd = self.decl(DefKind::Field, &f.name.name, f.id, f.span, d, true);
            self.tables.resolutions.insert(f.name.id, Res::Def(fd));
            self.tables.def_types.insert(fd, ty.clone());
            self.record(f.id, &ty);
            generated.push((f.name.name.clone(), ty));
            selected.push(ProjectionField {
                name: f.name.name,
                source: original,
                conversion,
                clone: false,
            });
        }
        let mut remaining = std::collections::HashMap::<String, usize>::new();
        for f in &selected {
            *remaining.entry(f.source.clone()).or_default() += 1;
        }
        for f in &mut selected {
            let count = remaining.get_mut(&f.source).unwrap();
            *count -= 1;
            if let Some(t) = source_fields.get(&f.source) {
                f.clone = !self.copyable(t)
                    && (patch
                        || self.tables.def(source_def).form == Some(Form::Frozen)
                        || *count > 0);
                if f.clone {
                    self.require_trait(t, "Clone", path.span);
                }
            }
        }
        self.tables.fields.insert(d, generated.clone());
        let output = self.tables.def_types[&d].clone();
        let form = if self.tables.def(d).form == Some(Form::Frozen) {
            "frozen"
        } else {
            "value"
        };
        let rendering = format!(
            "{form} type {} = {{ {} }}",
            self.tables.def(d).name,
            generated
                .iter()
                .map(|(n, t)| format!("{n}: {}", self.show(t)))
                .collect::<Vec<_>>()
                .join(", ")
        );
        self.tables.expansions.entry(d).or_default().push(rendering);
        if patch {
            self.tables.patches.insert(d, source.clone());
            self.tables
                .derives
                .entry(d)
                .or_default()
                .push("Schema".into());
            let method = self.generated_function(
                d,
                "apply",
                Some(ParamMode::Default),
                vec![("target".into(), ParamMode::Inout, source.clone())],
                Ty::Unit,
            );
            if generated.iter().any(|(_,t)|matches!(t,Ty::Adt {args,..} if args.first().is_some_and(|t|!self.copyable(t)))) {self.tables.fn_sigs.get_mut(&method).unwrap().effects.insert(Effect::Alloc);}
            self.tables.generated_bodies.insert(
                method,
                GeneratedBody::Patch {
                    target: source.clone(),
                    fields: selected.iter().map(|f| f.source.clone()).collect(),
                    operations: selected.clone(),
                },
            );
            let frozen = self.tables.def(source_def).form == Some(Form::Frozen);
            let body=selected.iter().map(|f| {
                let copy=source_fields.get(&f.source).is_some_and(|t|self.copyable(t));
                let value=if copy {"value"}else{"value.clone()"};
                let update=if frozen {format!("target = {{ ..target, {}: {value} }}",f.source)}else{format!("target.{} = {value}",f.source)};
                format!("match self.{} {{ Patch.Unchanged => (), Patch.Set(value) => {{ {update} }} }}",f.name)
            }).collect::<Vec<_>>().join("\n  ");
            if frozen {
                self.tables
                    .fn_sigs
                    .get_mut(&method)
                    .unwrap()
                    .effects
                    .insert(Effect::Alloc);
            }
            let rendering = format!(
                "impl {} {{ fn apply(self, inout target: {}) {{\n  {body}\n}} }}\n// Schema: omitted = Unchanged; null on Option = Set(None); unknown = Shape",
                self.tables.def(d).name,
                self.show(&source)
            );
            self.tables.expansions.entry(d).or_default().push(rendering);
            for (_, ty) in &generated {
                if let Ty::Adt { args, .. } = ty {
                    if let Some(t) = args.first() {
                        self.require_trait(t, "Clone", path.span);
                    }
                }
            }
        } else {
            for (name, ty) in &source_fields {
                // @ref LLP 0001.019#3-data-shaping-two-generated-declaration-forms-and-one-derive — an omitted generic payload may later own an obligation
                if !selected.iter().any(|f| &f.source == name) && self.contains_obligation(ty) {
                    self.error(
                        "E_RESOURCE_UNCLOSED",
                        path.span,
                        format!("projection would discard accountable source field {name}"),
                    );
                }
            }
            self.tables.projections.insert(d, source.clone());
            let method = self.generated_function(
                d,
                "from",
                None,
                vec![("x".into(), ParamMode::Own, source.clone())],
                output.clone(),
            );
            if self.tables.def(d).form == Some(Form::Frozen)
                || selected.iter().any(|f| {
                    f.clone
                        || f.conversion.is_some_and(|m| {
                            self.tables.fn_sigs[&m].effects.contains(Effect::Alloc)
                        })
                })
            {
                self.tables
                    .fn_sigs
                    .get_mut(&method)
                    .unwrap()
                    .effects
                    .insert(Effect::Alloc);
            }
            self.tables
                .from_impls
                .insert((source.clone(), output.clone()), method);
            self.tables.generated_bodies.insert(
                method,
                GeneratedBody::Projection {
                    source: source.clone(),
                    fields: selected.clone(),
                },
            );
            let body = selected
                .iter()
                .map(|f| {
                    format!(
                        "{}: {}",
                        f.name,
                        if let Some(c) = f.conversion {
                            format!(
                                "{}.from(x.{}{})",
                                self.tables.def(self.tables.def(c).parent.unwrap()).name,
                                f.source,
                                if f.clone { ".clone()" } else { "" }
                            )
                        } else {
                            format!("x.{}{}", f.source, if f.clone { ".clone()" } else { "" })
                        }
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let rendering = format!(
                "impl From<{}> for {} {{ fn from(own x: {}) -> {} {{ {} {{ {body} }} }} }}",
                self.show(&source),
                self.show(&output),
                self.show(&source),
                self.show(&output),
                self.show(&output)
            );
            self.tables.expansions.entry(d).or_default().push(rendering);
        }
        self.pending_shapes.remove(&d);
        active.remove(&d);
        self.scopes.pop();
        self.module = old_module;
    }
    pub fn generated_function(
        &mut self,
        owner: DefId,
        name: &str,
        mode: Option<ParamMode>,
        params: Vec<(String, ParamMode, Ty)>,
        ret: Ty,
    ) -> DefId {
        let mut info = builtins::info(DefKind::Fn, name, Some(owner));
        info.is_pub = self.tables.def(owner).is_pub;
        info.state = Some(ItemState::Complete);
        let d = self.tables.add_def(info);
        let params = params
            .into_iter()
            .map(|(n, m, t)| {
                let mut p = builtins::info(DefKind::Param, &n, Some(d));
                p.param_mode = Some(m);
                p.mutable = m == ParamMode::Inout;
                let p = self.tables.add_def(p);
                self.tables.def_types.insert(p, t.clone());
                (p, m, t)
            })
            .collect();
        let generics = self
            .tables
            .generics
            .get(&owner)
            .cloned()
            .unwrap_or_default();
        self.tables.generics.insert(d, generics.clone());
        self.tables.fn_sigs.insert(
            d,
            FnSig {
                def: d,
                is_async: false,
                generics,
                self_mode: mode,
                params,
                ret,
                effects: EffectSet::empty(),
                effects_declared: true,
                uses: vec![],
                uses_declared: true,
            },
        );
        self.tables.item_states.insert(d, ItemState::Complete);
        self.members
            .entry(owner)
            .or_default()
            .entry(name.into())
            .or_insert(d);
        if mode.is_some() {
            if let Some(t) = self.tables.def_types.get(&owner) {
                self.tables.method_receivers.insert(d, t.clone());
            }
        }
        d
    }
    fn derive_from(&mut self, d: DefId) {
        let target = self.tables.def_types[&d].clone();
        let mut payloads = HashSet::new();
        for (variant, ts) in self.tables.variants.get(&d).cloned().unwrap_or_default() {
            let span =
                self.tables
                    .def(variant)
                    .span
                    .unwrap_or(Span::new(laser_core::FileId(0), 0, 0));
            if ts.len() != 1 {
                self.error(
                    "E_TYPE_MISMATCH",
                    span,
                    "derive(From) requires exactly one payload per variant",
                );
                continue;
            }
            let source = ts[0].clone();
            if !payloads.insert(source.clone()) {
                self.error(
                    "E_AMBIGUOUS_FROM",
                    span,
                    format!("more than one variant converts from {}", self.show(&source)),
                );
                self.tables.from_impls.remove(&(source, target.clone()));
                continue;
            }
            let method = self.generated_function(
                d,
                "from",
                None,
                vec![("x".into(), ParamMode::Own, source.clone())],
                target.clone(),
            );
            self.tables
                .from_impls
                .insert((source.clone(), target.clone()), method);
            self.tables
                .generated_bodies
                .insert(method, GeneratedBody::Variant { variant });
            let rendering = format!(
                "impl From<{}> for {} {{ fn from(own x: {}) -> {} {{ {}.{}(x) }} }}",
                self.show(&source),
                self.show(&target),
                self.show(&source),
                self.show(&target),
                self.show(&target),
                self.tables.def(variant).name
            );
            self.tables.expansions.entry(d).or_default().push(rendering);
        }
    }
    pub fn derived_from(&mut self, source: &Ty, target: &Ty, span: Span) -> Option<DefId> {
        if let Some(d) = self
            .tables
            .from_impls
            .get(&(source.clone(), target.clone()))
        {
            return Some(*d);
        }
        let Ty::Adt { def, args } = target else {
            return None;
        };
        let template = self.tables.def_types.get(def)?.clone();
        let vars = self
            .tables
            .generics
            .get(def)
            .into_iter()
            .flatten()
            .copied()
            .zip(args.iter().cloned())
            .collect();
        if let Some(input) = self.tables.projections.get(def) {
            if substitute(input, &vars) == *source {
                return self
                    .tables
                    .from_impls
                    .get(&(input.clone(), template))
                    .copied();
            }
        }
        let candidates = self
            .tables
            .variants
            .get(def)
            .into_iter()
            .flatten()
            .filter(|(_, ts)| ts.len() == 1)
            .filter_map(|(_, ts)| {
                self.tables
                    .from_impls
                    .get(&(ts[0].clone(), template.clone()))
                    .map(|d| (*d, substitute(&ts[0], &vars)))
            })
            .collect::<Vec<_>>();
        let matches = candidates
            .into_iter()
            .filter(|(_, input)| self.infer.can_unify(input, source))
            .collect::<Vec<_>>();
        if matches.len() > 1 {
            self.error(
                "E_AMBIGUOUS_FROM",
                span,
                "generic substitution gives multiple variants the same From payload",
            );
            return None;
        }
        let (method, input) = matches.first()?;
        self.infer.unify(input, source);
        Some(*method)
    }
    pub fn try_convert(&mut self, node: NodeId, source: &Ty, target: &Ty, span: Span) {
        if self.infer.unify(source, target) {
            return;
        }
        let source = self.infer.resolve(source);
        let target = self.infer.resolve(target);
        if let Some(d) = self.derived_from(&source, &target, span) {
            // @ref LLP 0001.019#3-data-shaping-two-generated-declaration-forms-and-one-derive — implicit From performs the same work as an explicit conversion
            self.record_generated_call(d, span);
            self.tables.try_conversions.insert(node, d);
            if let Ty::Adt { args, .. } = target {
                self.tables.try_conversion_args.insert(node, args);
            }
        } else {
            self.error(
                "E_INVALID_TRY",
                span,
                format!(
                    "? cannot convert {} into {}; derive From on the error enum",
                    self.show(&source),
                    self.show(&target)
                ),
            );
        }
    }
    pub fn record_generated_call(&mut self, method: DefId, span: Span) {
        let signature = self.tables.fn_sigs[&method].clone();
        self.read_capability_transfer(method, span);
        for effect in &signature.effects.effects {
            self.effect(*effect);
        }
        if let Some(caller) = self.current {
            self.calls
                .entry(caller)
                .or_default()
                .push(crate::check::CallEdge {
                    callee: method,
                    span,
                    provided: self.provided.clone(),
                    effect_args: std::collections::HashMap::new(),
                    specification: None,
                });
        }
    }
}

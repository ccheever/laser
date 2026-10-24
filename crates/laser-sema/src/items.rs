//! Declaration collection precedes body checking, including recursive calls.
use crate::{
    check::{Checker, Flow},
    infer::{Infer, unresolved},
    tables::*,
    types::*,
};
use laser_core::Span;
use laser_syntax::ast::*;
impl Checker<'_> {
    pub fn declare(&mut self, i: &Item, parent: DefId) {
        let kind = match &i.kind {
            ItemKind::Fn(_) => DefKind::Fn,
            ItemKind::Type(_) => DefKind::Record,
            ItemKind::Enum(_) => DefKind::Enum,
            ItemKind::Trait(_) => DefKind::Trait,
            ItemKind::Resource(_) => DefKind::Resource,
            ItemKind::Const(_) => DefKind::Const,
            ItemKind::Test(_) => DefKind::Test,
            ItemKind::Impl(_) => DefKind::Impl,
            ItemKind::Import(_) => return,
        };
        let name = i
            .name()
            .map(|i| i.name.clone())
            .unwrap_or_else(|| match &i.kind {
                ItemKind::Test(t) => format!(
                    "{} {}",
                    if t.is_property { "property" } else { "test" },
                    t.name
                ),
                _ => format!("impl#{}", i.id.0),
            });
        let d = self.decl(kind, &name, i.id, i.span, parent, i.is_pub);
        if let Some(n) = i.name() {
            self.tables.resolutions.insert(n.id, Res::Def(d));
        }
        self.state(d, ItemState::Complete);
        let gs = match &i.kind {
            ItemKind::Fn(f) => &f.generics,
            ItemKind::Type(t) => &t.generics,
            ItemKind::Enum(e) => &e.generics,
            ItemKind::Resource(r) => &r.generics,
            ItemKind::Trait(t) => &t.generics,
            ItemKind::Impl(i) => &i.generics,
            _ => return,
        };
        self.declare_generics(d, gs);
        if let ItemKind::Enum(e) = &i.kind {
            let mut variants = vec![];
            for v in &e.variants {
                let vd = self.decl(DefKind::Variant, &v.name.name, v.id, v.span, d, i.is_pub);
                self.tables.resolutions.insert(v.name.id, Res::Def(vd));
                variants.push((vd, vec![]));
            }
            self.tables.variants.insert(d, variants);
        }
    }
    fn declare_generics(&mut self, d: DefId, gs: &[GenericParam]) {
        let mut ids = vec![];
        for g in gs {
            let id = self.decl(DefKind::Generic, &g.name.name, g.id, g.span, d, false);
            self.tables.resolutions.insert(g.name.id, Res::Def(id));
            self.tables.bounds.insert(
                id,
                g.bounds
                    .iter()
                    .filter_map(|p| p.segments.last().map(|s| s.name.name.clone()))
                    .collect(),
            );
            ids.push(id);
        }
        self.tables.generics.insert(d, ids);
    }
    pub fn signature(&mut self, i: &Item, systems: bool) {
        let Some(d) = self.items.get(&i.id).copied() else {
            return;
        };
        self.current = Some(d);
        let before = self.diags.error_count();
        self.generic_scope(d);
        let generics = match &i.kind {
            ItemKind::Fn(f) => &f.generics,
            ItemKind::Type(t) => &t.generics,
            ItemKind::Enum(e) => &e.generics,
            ItemKind::Resource(r) => &r.generics,
            ItemKind::Impl(im) => &im.generics,
            _ => &[][..],
        };
        for g in generics {
            for bound in &g.bounds {
                if let Some(trait_def) = self.resolve_path(bound) {
                    if self.tables.def(trait_def).kind != DefKind::Trait {
                        self.error(
                            "E_MISSING_BOUND",
                            bound.span,
                            "generic bound must name a builtin trait",
                        );
                    } else if self.tables.def(trait_def).span.is_some() {
                        self.unsupported(bound.span, "user trait bound");
                    }
                }
            }
        }
        if let Some(a) = i.attr("trap_free") {
            if matches!(i.kind, ItemKind::Fn(_)) && a.args.is_empty() {
                self.tables.trap_free.insert(d);
            } else {
                self.unsupported(a.span, "trap_free requires a function and no arguments");
            }
        }
        for a in &i.attrs {
            if matches!(
                a.name.name.as_str(),
                "layout" | "target" | "extern" | "unsafe"
            ) {
                self.unsupported(a.span, &format!("#[{}]", a.name.name));
            }
            if matches!(a.name.name.as_str(), "builtin" | "intrinsic") {
                self.unsupported(a.span, "user builtin/intrinsic authority");
            }
        }
        if let Some(a) = i.attr("derive") {
            let names = a
                .args
                .iter()
                .filter_map(|a| {
                    if let AttrArg::Ident(i) = a {
                        Some(i.name.clone())
                    } else {
                        None
                    }
                })
                .collect();
            self.tables.derives.insert(d, names);
        }
        let gs = self.tables.generics.get(&d).cloned().unwrap_or_default();
        let ty = Ty::adt(d, gs.iter().copied().map(Ty::Param).collect());
        match &i.kind {
            ItemKind::Type(t) => {
                self.tables.defs[d.0 as usize].form =
                    Some(
                        t.form
                            .unwrap_or(if systems { Form::Value } else { Form::Object }),
                    );
                self.tables.def_types.insert(d, ty);
                match &t.def {
                    TypeDef::Record(fields) => {
                        let fields = self.field_types(d, fields);
                        self.tables.fields.insert(d, fields);
                    }
                    TypeDef::Alias(t) => {
                        if let TypeKind::Newtype(inner) = &t.kind {
                            self.nominal_signature(d, inner, None);
                        } else if let TypeKind::Refined { inner, pred } = &t.kind {
                            self.nominal_signature(d, inner, Some(pred));
                        } else {
                            if !gs.is_empty() {
                                self.unsupported(t.span, "generic type alias");
                            }
                            let ty = self.type_node(t);
                            self.aliases.insert(d, ty.clone());
                            self.tables.def_types.insert(d, ty);
                        }
                    }
                    TypeDef::Opaque => self.unsupported(i.span, "user opaque type"),
                    TypeDef::Projection { source, fields } => self.shape(d, source, fields, false),
                    TypeDef::Patch { source, fields } => self.shape(d, source, fields, true),
                }
            }
            ItemKind::Enum(e) => {
                self.tables.defs[d.0 as usize].form = Some(Form::Value);
                self.tables.def_types.insert(d, ty.clone());
                let mut variants = vec![];
                for v in &e.variants {
                    let vd = self.items[&v.id];
                    let fs = match &v.payload {
                        VariantPayload::Unit => vec![],
                        VariantPayload::Tuple(ts) => ts
                            .iter()
                            .enumerate()
                            .map(|(n, t)| (n.to_string(), self.type_node(t)))
                            .collect(),
                        VariantPayload::Record(fs) => self.field_types(vd, fs),
                    };
                    variants.push((vd, fs.iter().map(|(_, t)| t.clone()).collect()));
                    self.tables.fields.insert(vd, fs);
                    self.tables.def_types.insert(vd, ty.clone());
                }
                self.tables.variants.insert(d, variants);
            }
            ItemKind::Resource(r) => {
                self.tables.def_types.insert(d, ty.clone());
                let fs = self.field_types(d, &r.fields);
                self.tables.fields.insert(d, fs);
                let old = self.self_ty.replace(ty.clone());
                for method in &r.signatures {
                    self.declare(method, d);
                    self.signature(method, systems);
                    if let Some(md) = self.items.get(&method.id) {
                        self.tables.method_receivers.insert(*md, ty.clone());
                    }
                }
                self.self_ty = old;
                self.resource_handle(d, &ty);
                if !r
                    .signatures
                    .iter()
                    .any(|i| matches!(&i.kind,ItemKind::Fn(f) if f.name.name=="close" && f.self_param.as_ref().is_some_and(|s|s.mode==ParamMode::Own)))
                {
                    self.error(
                        "E_RESOURCE_UNCLOSED",
                        i.span,
                        "resource declaration requires close(own self)",
                    );
                }
            }
            ItemKind::Fn(f) => self.function_signature(d, f),
            ItemKind::Impl(im) => {
                let trait_def = im.trait_.as_ref().and_then(|p| self.resolve_path(p));
                if trait_def.is_some_and(|d| !self.trait_records.contains_key(&d)) {
                    self.unsupported(i.span, "impl Trait for");
                }
                let mut methods = vec![];
                let ty = self.type_node(&im.for_type);
                let old = self.self_ty.replace(ty.clone());
                let parent = if let Ty::Adt { def, .. } = &ty {
                    *def
                } else {
                    d
                };
                for m in &im.items {
                    match m {
                        ImplItem::Fn(m) => {
                            let existing = m
                                .name()
                                .and_then(|n| {
                                    self.members.get(&parent).and_then(|ms| ms.get(&n.name))
                                })
                                .copied();
                            if let Some(md) = existing.filter(|md| {
                                self.tables.def(*md).kind == DefKind::Fn
                                    && self.tables.def(parent).kind == DefKind::Resource
                            }) {
                                self.items.insert(m.id, md);
                                self.tables.resolutions.insert(m.id, Res::Def(md));
                            } else {
                                self.declare(m, parent);
                            }
                            if let Some(md) = self.items.get(&m.id).copied() {
                                let mut all = gs.clone();
                                all.extend(
                                    self.tables.generics.get(&md).cloned().unwrap_or_default(),
                                );
                                self.tables.generics.insert(md, all);
                            }
                            self.signature(m, systems);
                            if let Some(md) = self.items.get(&m.id) {
                                self.tables.method_receivers.insert(*md, ty.clone());
                                methods.push(*md);
                            }
                        }
                        ImplItem::Type(m) => self.unsupported(m.span, "associated type"),
                        ImplItem::AssocType(_, t) => self.unsupported(t.span, "associated type"),
                    }
                }
                self.self_ty = old;
                if let Some(trait_def) = trait_def {
                    self.trait_impls.push((trait_def, ty, methods, i.span));
                }
            }
            ItemKind::Trait(t) => self.trait_signature(d, t, i.span),
            ItemKind::Const(c) => {
                if let Some(t) = &c.ty {
                    let ty = self.type_node(t);
                    self.tables.def_types.insert(d, ty);
                }
            }
            ItemKind::Test(_) => {
                self.tables.tests.push(d);
                self.tables.fn_sigs.insert(
                    d,
                    FnSig {
                        def: d,
                        is_async: true,
                        generics: vec![],
                        self_mode: None,
                        params: vec![],
                        ret: Ty::Unit,
                        effects: EffectSet::empty(),
                        effects_declared: false,
                        uses: vec![],
                        uses_declared: false,
                    },
                );
            }
            ItemKind::Import(_) => {}
        }
        self.scopes.pop();
        self.current = Some(d);
        if self.diags.error_count() > before {
            self.state(d, ItemState::Invalid);
        }
        self.current = None;
    }
    fn resource_handle(&mut self, d: DefId, ty: &Ty) {
        if self
            .members
            .get(&d)
            .is_some_and(|m| m.contains_key("handle"))
        {
            return;
        }
        let mut info = crate::builtins::info(DefKind::Fn, "handle", Some(d));
        info.builtin = Some("resource.handle".into());
        info.state = Some(ItemState::Complete);
        let method = self.tables.add_def(info);
        self.members
            .entry(d)
            .or_default()
            .insert("handle".into(), method);
        let generics = self.tables.generics.get(&d).cloned().unwrap_or_default();
        self.tables.fn_sigs.insert(
            method,
            FnSig {
                def: method,
                is_async: false,
                generics: generics.clone(),
                self_mode: Some(ParamMode::Default),
                params: vec![],
                ret: self.builtin_ty("Handle", vec![ty.clone()]),
                effects: EffectSet::empty(),
                effects_declared: true,
                uses: vec![],
                uses_declared: true,
            },
        );
        self.tables.generics.insert(method, generics);
        self.tables.method_receivers.insert(method, ty.clone());
        self.state(method, ItemState::Complete);
    }
    fn field_types(&mut self, d: DefId, fs: &[Field]) -> Vec<(String, Ty)> {
        fs.iter()
            .map(|f| {
                let ty = self.type_node(&f.ty);
                let fd = self.decl(DefKind::Field, &f.name.name, f.id, f.span, d, true);
                self.tables.resolutions.insert(f.name.id, Res::Def(fd));
                self.field_type_spans.insert(fd, f.ty.span);
                self.tables.def_types.insert(fd, ty.clone());
                self.record(f.id, &ty);
                (f.name.name.clone(), ty)
            })
            .collect()
    }
    fn function_signature(&mut self, d: DefId, f: &FnDecl) {
        let mut params = vec![];
        if let Some(s) = &f.self_param {
            let name = Ident {
                id: s.id,
                span: s.span,
                name: "self".into(),
            };
            let ty = self.self_ty.clone().unwrap_or(Ty::Error);
            let sd = self.bind(
                &name,
                DefKind::Param,
                ty,
                s.mode == ParamMode::Inout,
                Some(s.mode),
            );
            self.tables.resolutions.insert(s.id, Res::SelfValue(sd));
        }
        for p in &f.params {
            let ty = self.type_node(&p.ty);
            let pd = self.bind(
                &p.name,
                DefKind::Param,
                ty.clone(),
                p.mode == ParamMode::Inout,
                Some(p.mode),
            );
            self.record(p.id, &ty);
            self.tables.resolutions.insert(p.id, Res::Def(pd));
            params.push((pd, p.mode, ty));
        }
        let ret = f
            .ret
            .as_ref()
            .map(|t| self.type_node(t))
            .unwrap_or(Ty::Unit);
        if matches!(ret, Ty::View { .. })
            && !matches!(f.ret.as_ref().map(|t| &t.kind), Some(TypeKind::At { .. }))
        {
            self.error(
                "E_VIEW_STORED",
                f.name.span,
                "a view cannot escape through a function result",
            );
        }
        let effects = self.row(f.effects.as_ref());
        for name in &f.uses {
            if let Some(ty) = self.capability_name(&name.name) {
                self.bind(name, DefKind::Provided, ty, false, None);
            } else {
                self.error(
                    "E_UNRESOLVED_NAME",
                    name.span,
                    format!("unknown capability {}", name.name),
                );
            }
        }
        let sig = FnSig {
            def: d,
            is_async: f.is_async,
            generics: self.tables.generics.get(&d).cloned().unwrap_or_default(),
            self_mode: f.self_param.as_ref().map(|s| s.mode),
            params,
            ret,
            effects,
            effects_declared: f.effects.is_some(),
            uses: f.uses.iter().map(|n| n.name.clone()).collect(),
            uses_declared: !f.uses.is_empty(),
        };
        self.tables.fn_sigs.insert(d, sig);
        self.view_signature(d, f);
        let pos = f.ret.as_ref().map(|t| t.span.end).or_else(|| {
            if !f.uses.is_empty() {
                return None;
            }
            match &f.body {
                FnBody::Block(b) => Some(b.span.start),
                FnBody::Todo(s) => Some(s.start),
                FnBody::None => None,
            }
        });
        if let Some(pos) = pos {
            self.fn_insert
                .insert(d, Span::new(f.name.span.file, pos, pos));
        }
        if f.name.name == "main" && self.self_ty.is_none() {
            if self.tables.main.is_some() {
                self.error("E_DUPLICATE_DEFINITION", f.name.span, "more than one main");
            } else {
                self.tables.main = Some(d);
            }
            self.check_main(d, f.name.span);
        }
        if matches!(f.body, FnBody::Todo(_)) {
            self.state(d, ItemState::Incomplete);
        }
    }
    fn check_main(&mut self, d: DefId, span: Span) {
        let sig = &self.tables.fn_sigs[&d];
        let valid = sig.params.len() == 1
            && self.adt_name(&sig.params[0].2) == Some("Caps")
            && (sig.ret == Ty::Unit
                || matches!(&sig.ret,Ty::Adt{args,..} if self.adt_name(&sig.ret)==Some("Result")&&args.len()==2&&args[0]==Ty::Unit));
        if !valid {
            self.error(
                "E_TYPE_MISMATCH",
                span,
                "main must take caps: Caps and return () or Result<(), E>",
            );
        }
    }
    pub fn body_item(&mut self, i: &Item) {
        let Some(d) = self.items.get(&i.id).copied() else {
            return;
        };
        match &i.kind {
            ItemKind::Impl(im) => {
                for m in &im.items {
                    if let ImplItem::Fn(m) = m {
                        self.body_item(m);
                    }
                }
                return;
            }
            ItemKind::Resource(r) => {
                for m in &r.signatures {
                    self.body_item(m);
                }
                return;
            }
            _ => {}
        }
        self.current = Some(d);
        self.scopes.clear();
        self.generic_scope(d);
        self.flow = Flow::default();
        self.record_last_names(i);
        #[cfg(not(test))]
        let budget = crate::infer::INFERENCE_BUDGET;
        #[cfg(test)]
        let budget = self.inference_budget;
        self.infer = Infer::with_budget(budget);
        self.regions.clear();
        self.provided.clear();
        self.loops.clear();
        self.capture_stack.clear();
        self.self_ty = self.tables.method_receivers.get(&d).cloned();
        self.test = matches!(i.kind, ItemKind::Test(_));
        let previous_ghost = self.ghost_context;
        self.ghost_context = matches!(&i.kind, ItemKind::Test(t) if t.is_property);
        self.async_ok = self.test;
        self.ret = Ty::Unit;
        self.closing_self = None;
        self.projecting = false;
        match &i.kind {
            ItemKind::Fn(f) => {
                if let Some(sig) = self.tables.fn_sigs.get(&d).cloned() {
                    self.ret = sig.ret;
                    self.async_ok = sig.is_async;
                    let defs = self
                        .tables
                        .defs
                        .iter()
                        .enumerate()
                        .filter(|(_, i)| {
                            i.parent == Some(d)
                                && (f.self_param.as_ref().is_some_and(|s| i.node == Some(s.id))
                                    || f.params.iter().any(|p| i.node == Some(p.name.id))
                                    || f.uses.iter().any(|n| i.node == Some(n.id)))
                        })
                        .map(|(n, i)| (i.name.clone(), DefId(n as u32)))
                        .collect::<Vec<_>>();
                    for (n, id) in defs {
                        if self.tables.read_bindings.contains(&id)
                            || self.tables.def(id).param_mode == Some(ParamMode::Read)
                        {
                            self.flow.read.insert(id);
                            self.tables.read_bindings.insert(id);
                        }
                        self.initialize_borrowed_callback(id);
                        if n == "self"
                            && f.name.name == "close"
                            && sig.self_mode == Some(ParamMode::Own)
                            && self.self_ty.as_ref().is_some_and(|t| self.resource(t))
                        {
                            self.closing_self = Some(id);
                        }
                        if let Some(s) = self.scopes.last_mut() {
                            s.insert(n, id);
                        }
                        if self.tables.def(id).param_mode == Some(ParamMode::Own)
                            && self
                                .tables
                                .def_types
                                .get(&id)
                                .is_some_and(|ty| self.accountable(ty))
                        {
                            let ty = self.tables.def_types[&id].clone();
                            self.register_resource(id, &ty);
                        }
                    }
                    self.provided = sig.uses;
                }
                self.function_clause_context = true;
                self.check_contracts(d, f);
                if let Some(measure) = &f.decreases {
                    self.check_measure(measure);
                }
                self.function_clause_context = false;
                if let FnBody::Block(b) = &f.body {
                    self.specification_entry_block(b);
                    let want = self.ret.clone();
                    let got = if want == Ty::Unit {
                        self.discard_block(b)
                    } else {
                        self.block(b, Some(&want))
                    };
                    self.expect(&got, &want, b.span);
                    self.check_view_tail(b);
                    self.escape_region(&got, None, b.span);
                    if want != Ty::Unit {
                        self.escape_block_result(b);
                    }
                    self.check_live_resources(b.span);
                    if got != Ty::Never {
                        self.contract_exit();
                    }
                    self.check_postcondition_exits(d);
                } else if matches!(f.body, FnBody::None) && self.self_ty.is_none() {
                    self.unsupported(i.span, "bodyless user function");
                }
            }
            ItemKind::Type(t) => {
                if let TypeDef::Alias(Type {
                    kind: TypeKind::Refined { pred, .. },
                    ..
                }) = &t.def
                {
                    self.refinement_body(d, pred);
                }
            }
            ItemKind::Test(t) => {
                if t.is_property {
                    self.tables.properties.insert(d);
                }
                if t.is_property {
                    let got = self.block(&t.body, Some(&Ty::Unit));
                    self.expect(&got, &Ty::Unit, t.body.span);
                } else {
                    self.discard_block(&t.body);
                }
                self.check_live_resources(t.body.span);
            }
            ItemKind::Const(c) => {
                let expected = self.tables.def_types.get(&d).cloned();
                let ty = self.expr(&c.value, expected.as_ref());
                if self.capability(&ty) {
                    self.error(
                        "E_AMBIENT_AUTHORITY",
                        c.value.span,
                        "const cannot hold a capability",
                    );
                } else if matches!(&ty,Ty::Adt{def,..} if self.tables.def(*def).form==Some(Form::Object))
                {
                    self.unsupported(c.value.span, "const containing mutable object state");
                } else if !self.copyable(&ty) || !constant_expr(&c.value, &self.tables) {
                    self.unsupported(
                        c.value.span,
                        "const initializer other than literals and copyable constructors",
                    );
                }
                self.tables.def_types.insert(d, ty);
            }
            _ => {}
        }
        self.finish_callable_bounds();
        self.finish_trait_bounds();
        self.finish_instances();
        let mut owned = std::collections::HashSet::from([d]);
        for (n, info) in self.tables.defs.iter().enumerate() {
            if info.parent.is_some_and(|p| owned.contains(&p)) {
                owned.insert(DefId(n as u32));
            }
        }
        let nodes = self
            .node_owner
            .iter()
            .filter(|(_, owner)| owned.contains(owner))
            .map(|(n, _)| *n)
            .collect::<Vec<_>>();
        let mut cannot_infer = false;
        for node in nodes {
            if let Some(contracts) = self.tables.callables.get_mut(&node) {
                for contract in contracts {
                    contract.sig.ret = self.infer.resolve(&contract.sig.ret);
                    for (_, _, ty) in &mut contract.sig.params {
                        *ty = self.infer.resolve(ty);
                    }
                    for (_, ty) in &mut contract.type_args {
                        *ty = self.infer.resolve(ty);
                    }
                }
            }
            if let Some(t) = self.tables.types.get(&node).cloned() {
                let t = self.infer.resolve(&t);
                if unresolved(&t) {
                    cannot_infer = true;
                    self.tables.types.remove(&node);
                } else {
                    self.tables.types.insert(node, t);
                }
            }
        }
        let defs = self
            .tables
            .defs
            .iter()
            .enumerate()
            .filter(|(n, _)| owned.contains(&DefId(*n as u32)))
            .map(|(n, _)| DefId(n as u32))
            .collect::<Vec<_>>();
        for def in defs {
            if let Some(t) = self.tables.def_types.get(&def).cloned() {
                let ty = self.infer.resolve(&t);
                if unresolved(&ty) {
                    self.tables.def_types.remove(&def);
                } else {
                    self.tables.def_types.insert(def, ty);
                }
            }
        }
        let method_nodes = self.tables.methods.keys().copied().collect::<Vec<_>>();
        for n in method_nodes {
            if self.node_owner.get(&n).is_some_and(|d| owned.contains(d)) {
                if let Some(m) = self.tables.methods.get_mut(&n) {
                    for t in &mut m.generic_args {
                        *t = self.infer.resolve(t);
                    }
                }
            }
        }
        for nested in &owned {
            if let Some(sig) = self.tables.fn_sigs.get_mut(nested) {
                sig.ret = self.infer.resolve(&sig.ret);
                for (_, _, t) in &mut sig.params {
                    *t = self.infer.resolve(t);
                }
            }
        }
        if self.infer.exhausted {
            self.error("E_INFERENCE_BUDGET", i.span, "body inference exhausted its deterministic work budget; add type annotations or split this item");
        }
        if cannot_infer && !self.infer.exhausted {
            self.error(
                "E_CANNOT_INFER",
                i.span,
                "cannot infer an unconstrained type; add a type annotation",
            );
        }
        self.current = None;
        self.scopes.clear();
        self.self_ty = None;
        self.ghost_context = previous_ghost;
    }
}
fn constant_expr(e: &Expr, tables: &Tables) -> bool {
    match &e.kind {
        ExprKind::Lit(_) => true,
        ExprKind::Tuple(es) => es.iter().all(|e|constant_expr(e,tables)),
        ExprKind::Record { fields, .. } => fields
            .iter()
            .all(|f| f.value.as_ref().is_some_and(|e|constant_expr(e,tables))),
        ExprKind::Call { callee, args } => {
            let constructor=match &callee.kind { ExprKind::Path(p)=>tables.res(p.id).is_some_and(|r|matches!(r,Res::Def(d) if tables.def(d).kind==DefKind::Variant)),_=>false };
            constructor && args.iter().all(|e|constant_expr(e,tables))
        }
        ExprKind::Path(p) => tables.res(p.id).is_some_and(|r|matches!(r,Res::Def(d) if matches!(tables.def(d).kind,DefKind::Const|DefKind::Variant))),
        _ => false,
    }
}

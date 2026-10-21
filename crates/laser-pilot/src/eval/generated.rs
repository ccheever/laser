//! @ref LLP 0001.019#3-data-shaping-two-generated-declaration-forms-and-one-derive — generated bodies use the ordinary evaluator
use super::program::{Program, RecordInfo, path_name, type_name};
use laser_core::{FileId, NodeId, diag::Diagnostics};
use laser_sema::DefId;
use laser_syntax::ast::*;
use std::collections::BTreeSet;

impl Program {
    fn nominal_key(&self, name: &str, args: Vec<String>) -> String {
        let name = self
            .names
            .get(name)
            .map(|d| format!("#{}", d.0))
            .unwrap_or_else(|| name.into());
        if args.is_empty() {
            name
        } else {
            format!("{name}<{}>", args.join(","))
        }
    }
    pub(super) fn type_key(&self, ty: &Type) -> String {
        match &ty.kind {
            TypeKind::Path(path) => self.nominal_key(
                &path_name(path),
                path.segments
                    .last()
                    .map(|s| s.args.iter().map(|t| self.type_key(t)).collect())
                    .unwrap_or_default(),
            ),
            TypeKind::Tuple(xs) => format!(
                "({})",
                xs.iter()
                    .map(|t| self.type_key(t))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            _ => type_text(ty),
        }
    }
    pub(super) fn checked_type_key(&self, ty: &laser_sema::Ty) -> String {
        use laser_sema::Ty;
        match ty {
            Ty::Adt { def, args } => {
                let name = format!("#{}", def.0);
                if args.is_empty() {
                    name
                } else {
                    format!(
                        "{name}<{}>",
                        args.iter()
                            .map(|t| self.checked_type_key(t))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                }
            }
            Ty::Tuple(xs) => format!(
                "({})",
                xs.iter()
                    .map(|t| self.checked_type_key(t))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            Ty::Int(k) => k.name().into(),
            Ty::Str => "string".into(),
            Ty::Bytes => "bytes".into(),
            Ty::Bool => "bool".into(),
            Ty::Float(_) => "f64".into(),
            Ty::Unit => "()".into(),
            Ty::Region { inner, .. } => self.checked_type_key(inner),
            _ => String::new(),
        }
    }
    pub(super) fn value_type_key(
        &self,
        value: &crate::value::Value,
        heap: &crate::heap::Heap,
    ) -> String {
        use crate::value::*;
        match value {
            Value::Record { def: CURSOR, .. } => self.nominal_key("Cursor", vec![]),
            Value::Record { def, .. } => format!("#{}", def.0),
            Value::Enum { def, payload, .. } => {
                let name = enum_name(*def);
                if name == "enum" {
                    format!("#{}", def.0)
                } else if *def == OPTION {
                    self.nominal_key(
                        name,
                        payload
                            .first()
                            .map(|v| vec![self.value_type_key(v, heap)])
                            .unwrap_or_default(),
                    )
                } else {
                    self.nominal_key(name, vec![])
                }
            }
            Value::Object(r) => heap
                .read(&crate::place::Place::root(*r))
                .map(|v| self.value_type_key(&v, heap))
                .unwrap_or_default(),
            Value::Frozen(r) => heap
                .read(&crate::place::Place::root(*r))
                .map(|v| self.nominal_key("Frozen", vec![self.value_type_key(&v, heap)]))
                .unwrap_or_default(),
            Value::List(xs) => self.nominal_key(
                "List",
                xs.first()
                    .map(|v| vec![self.value_type_key(v, heap)])
                    .unwrap_or_default(),
            ),
            Value::Tuple(xs) => format!(
                "({})",
                xs.iter()
                    .map(|v| self.value_type_key(v, heap))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            Value::Slice { .. } => self.nominal_key("Slice", vec![]),
            Value::Int { kind, .. } => kind.name().into(),
            Value::Str(_) => "string".into(),
            Value::Bytes(_) => "bytes".into(),
            Value::Bool(_) => "bool".into(),
            Value::Float(_) => "f64".into(),
            Value::Unit => "()".into(),
            _ => String::new(),
        }
    }
    pub(super) fn generate(&mut self, files: &[File]) {
        // LANE-STUB: synthesize from declaration field lists until the checker
        // exports generated AST bodies. Existing checked identities remain intact.
        let mut pending: Vec<_> = files
            .iter()
            .flat_map(|f| &f.items)
            .filter_map(|i| match &i.kind {
                ItemKind::Type(d)
                    if matches!(d.def, TypeDef::Projection { .. } | TypeDef::Patch { .. }) =>
                {
                    Some((self.item_def(i), d.clone()))
                }
                _ => None,
            })
            .collect();
        while !pending.is_empty() {
            let before = pending.len();
            pending.retain(|(def, decl)| !self.generate_shape(*def, decl));
            if pending.len() == before {
                break;
            }
        }
        for file in files {
            for item in &file.items {
                if let ItemKind::Enum(decl) = &item.kind {
                    let derived = item.attr("derive").is_some_and(|a| {
                        a.args
                            .iter()
                            .any(|a| matches!(a, AttrArg::Ident(i) if i.name == "From"))
                    });
                    if derived {
                        let target = self.item_def(item);
                        for (index, variant) in decl.variants.iter().enumerate() {
                            let VariantPayload::Tuple(types) = &variant.payload else {
                                continue;
                            };
                            if types.len() != 1 {
                                continue;
                            }
                            let source = self.type_key(&types[0]);
                            let method = format!("from{index}");
                            self.generated_source(&format!(
                                "impl {} {{ fn {method}(own x: {}) -> {} {{ {}.{}(x) }} }}",
                                decl.name.name,
                                type_text(&types[0]),
                                decl.name.name,
                                decl.name.name,
                                variant.name.name
                            ));
                            if let Some(def) =
                                self.names.get(&format!("{}.{method}", decl.name.name))
                            {
                                self.froms.insert((target, source), *def);
                            }
                        }
                    }
                }
                if let ItemKind::Trait(decl) = &item.kind {
                    self.generate_trait(files, decl);
                }
            }
        }
    }
    fn generate_shape(&mut self, def: DefId, decl: &TypeDecl) -> bool {
        let (source, fields, patch) = match &decl.def {
            TypeDef::Projection { source, fields } => (source, fields, false),
            TypeDef::Patch { source, fields } => (source, fields, true),
            _ => return true,
        };
        let source_name = path_name(source);
        let Some(source_def) = self.names.get(&source_name).copied() else {
            return false;
        };
        let Some(info) = self.records.get(&source_def).cloned() else {
            return false;
        };
        let mut generated = vec![];
        let mut values = vec![];
        for selection in fields {
            let target = selection
                .target
                .as_ref()
                .map(|t| t.name.as_str())
                .unwrap_or(&selection.name.name);
            let (field, expression) = if let Some(field) =
                info.fields.iter().find(|f| f.name.name == target)
            {
                (field.clone(), format!("x.{target}"))
            } else if let Some(nested) = self.names.get(target).and_then(|d| self.records.get(d)) {
                let Some(field) = info
                    .fields
                    .iter()
                    .find(|f| f.name.name == selection.name.name)
                else {
                    return false;
                };
                let mut field = field.clone();
                field.ty = named_type(&nested.name, field.ty.id, field.ty.span);
                (field, format!("{target}.from(x.{})", selection.name.name))
            } else {
                return false;
            };
            let mut field = field;
            field.name = selection.name.clone();
            if patch {
                let span = field.ty.span;
                field.ty = named_type(
                    &format!("Patch<{}>", type_text(&field.ty)),
                    field.ty.id,
                    span,
                );
            }
            values.push(format!("{}: {expression}", selection.name.name));
            generated.push(field);
        }
        self.records.insert(
            def,
            RecordInfo {
                name: decl.name.name.clone(),
                fields: generated,
                form: decl.form.unwrap_or(info.form),
                resource: false,
            },
        );
        if patch {
            self.patches.insert(def);
            let assignments = fields.iter().map(|f| format!("if self.{}.is_set() {{ target.{} = self.{}.clone().apply(target.{}.clone()) }}", f.name.name, f.name.name, f.name.name, f.name.name)).collect::<Vec<_>>().join("\n");
            self.generated_source(&format!(
                "impl {} {{ fn apply(self, inout target: {source_name}) {{\n{assignments}\n}} }}",
                decl.name.name
            ));
        } else {
            self.generated_source(&format!(
                "impl {} {{ fn from(own x: {source_name}) -> {} {{ {} {{ {} }} }} }}",
                decl.name.name,
                decl.name.name,
                decl.name.name,
                values.join(", ")
            ));
            if let Some(function) = self.names.get(&format!("{}.from", decl.name.name)) {
                self.froms
                    .insert((def, format!("#{}", source_def.0)), *function);
            }
        }
        true
    }
    fn generate_trait(&mut self, files: &[File], decl: &TraitDecl) {
        let methods: Vec<_> = decl
            .items
            .iter()
            .filter_map(|i| match i {
                TraitItem::Fn(i) => {
                    if let ItemKind::Fn(f) = &i.kind {
                        Some(f)
                    } else {
                        None
                    }
                }
                _ => None,
            })
            .collect();
        if !decl.generics.is_empty()
            || methods.len() != decl.items.len()
            || methods
                .iter()
                .any(|f| f.self_param.is_none() || !f.generics.is_empty())
        {
            return;
        }
        for implementation in files.iter().flat_map(|f| &f.items).filter_map(|i| {
            if let ItemKind::Impl(i) = &i.kind {
                Some(i)
            } else {
                None
            }
        }) {
            if implementation
                .trait_
                .as_ref()
                .is_none_or(|p| path_name(p) != decl.name.name)
            {
                continue;
            }
            let receiver = type_name(&implementation.for_type);
            let Some(receiver_def) = self.names.get(&receiver).copied() else {
                continue;
            };
            let mut authority = BTreeSet::new();
            for method in &methods {
                if let Some(def) = self.names.get(&format!("{receiver}.{}", method.name.name)) {
                    if let Some(sig) = self.tables.fn_sigs.get(def) {
                        authority.extend(sig.uses.iter().cloned());
                    } else if let Some(function) = self.functions.get(def) {
                        authority.extend(function.decl.uses.iter().map(|u| u.name.clone()));
                    }
                }
            }
            let uses = if authority.is_empty() {
                String::new()
            } else {
                format!(
                    " uses {}",
                    authority.iter().cloned().collect::<Vec<_>>().join(", ")
                )
            };
            let record = format!("{}Fns{}", decl.name.name, receiver_def.0);
            let fields = methods
                .iter()
                .map(|m| {
                    format!(
                        "{}: fn({}) -> {}",
                        m.name.name,
                        m.params
                            .iter()
                            .map(|p| format!(
                                "{}{}",
                                match p.mode {
                                    ParamMode::Default => "",
                                    ParamMode::Inout => "inout ",
                                    ParamMode::Own => "own ",
                                    ParamMode::Read => "read ",
                                },
                                type_text(&p.ty)
                            ))
                            .collect::<Vec<_>>()
                            .join(", "),
                        m.ret.as_ref().map(type_text).unwrap_or("()".into())
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let values = methods
                .iter()
                .map(|m| {
                    let args = m
                        .params
                        .iter()
                        .map(|p| p.name.name.clone())
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("{}: |{args}| x.{}({args})", m.name.name, m.name.name)
                })
                .collect::<Vec<_>>()
                .join(", ");
            let constructor = format!("{}of{}", decl.name.name, receiver_def.0);
            self.generated_source(&format!("value type {record} = {{ {fields} }}\nfn {constructor}(own x: {receiver}) -> {record}{uses} {{ {record} {{ {values} }} }}"));
            if let Some(def) = self.names.get(&constructor) {
                self.factories
                    .insert((format!("{}.of", decl.name.name), receiver_def), *def);
            }
        }
    }
    fn generated_source(&mut self, source: &str) {
        let start = 0x1000_0000 + self.functions.len() as u32 * 10_000;
        let mut diagnostics = Diagnostics::new();
        let (file, _) = laser_syntax::parse_file(FileId(u32::MAX), source, start, &mut diagnostics);
        assert!(
            !diagnostics.has_errors(),
            "generated source: {source}\n{:?}",
            diagnostics.items
        );
        for item in &file.items {
            match &item.kind {
                ItemKind::Fn(f) => self.record_generated_closures(f),
                ItemKind::Impl(i) => {
                    for item in &i.items {
                        if let ImplItem::Fn(Item {
                            kind: ItemKind::Fn(f),
                            ..
                        }) = item
                        {
                            self.record_generated_closures(f);
                        }
                    }
                }
                _ => {}
            }
            self.item(item, None, Form::Value);
        }
    }
    fn record_generated_closures(&mut self, decl: &FnDecl) {
        if let FnBody::Block(block) = &decl.body {
            let mut nodes = BTreeSet::new();
            let mut modes = vec![];
            let receiver = decl.params.first().map(|p| type_name(&p.ty));
            for stmt in &block.stmts {
                if let StmtKind::Expr(e) = &stmt.kind {
                    super::contracts::visit(e, &mut |e| {
                        if let ExprKind::Closure { body, .. } = &e.kind {
                            nodes.insert(e.id);
                            if let (Some(receiver), ExprKind::MethodCall { method, .. }) =
                                (&receiver, &body.kind)
                            {
                                if let Some(function) = self
                                    .names
                                    .get(&format!("{receiver}.{}", method.name))
                                    .and_then(|d| self.functions.get(d))
                                {
                                    modes.push((
                                        body.id,
                                        function.decl.params.iter().map(|p| p.mode).collect(),
                                    ));
                                }
                            }
                        }
                    });
                }
            }
            for node in &nodes {
                self.generated_capture_uses
                    .insert(*node, decl.uses.iter().map(|u| u.name.clone()).collect());
            }
            self.generated_closure_modes.extend(modes);
            self.generated_closures.extend(nodes);
        }
    }
}
fn type_text(ty: &Type) -> String {
    let mut diagnostics = Diagnostics::new();
    let (mut file, _) =
        laser_syntax::parse_file(FileId(0), "value type Rendered = i53", 0, &mut diagnostics);
    if let ItemKind::Type(decl) = &mut file.items[0].kind {
        decl.def = TypeDef::Alias(ty.clone());
    }
    laser_syntax::print_file(&file)
        .split_once(" = ")
        .unwrap()
        .1
        .trim()
        .to_owned()
}
fn named_type(name: &str, id: NodeId, span: laser_core::Span) -> Type {
    let mut diagnostics = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(
        FileId(0),
        &format!("value type Rendered = {name}"),
        id.0,
        &mut diagnostics,
    );
    let ItemKind::Type(TypeDecl {
        def: TypeDef::Alias(mut ty),
        ..
    }) = file.items.into_iter().next().unwrap().kind
    else {
        unreachable!()
    };
    ty.span = span;
    ty
}

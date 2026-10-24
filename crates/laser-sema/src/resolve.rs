//! Lexical names and package directory modules.
//! @ref LLP 0001.002#3-modules-packages-and-visibility — module and visibility rules
use crate::{builtins, check::Checker, tables::*, types::*};
use laser_core::{NodeId, Span};
use laser_syntax::ast::*;
use std::collections::HashMap;
impl Checker<'_> {
    pub fn module_for(&mut self, path: &str) -> DefId {
        let path = path.replace('/', ".");
        if let Some(d) = self.tables.module_paths.get(&path) {
            return *d;
        }
        let (prefix, name) = path.rsplit_once('.').unwrap_or(("", &path));
        let parent = self.module_for(prefix);
        let d = self
            .tables
            .add_def(builtins::info(DefKind::Module, name, Some(parent)));
        self.tables.module_paths.insert(path.clone(), d);
        self.members
            .entry(parent)
            .or_default()
            .insert(name.into(), d);
        d
    }
    pub fn lookup(&self, name: &str) -> Option<DefId> {
        self.scopes
            .iter()
            .rev()
            .find_map(|s| s.get(name).copied())
            .or_else(|| {
                self.members
                    .get(&self.module)
                    .and_then(|m| m.get(name))
                    .copied()
            })
            .or_else(|| {
                self.members
                    .get(&self.prelude)
                    .and_then(|m| m.get(name))
                    .copied()
            })
    }
    pub fn bind(
        &mut self,
        name: &Ident,
        kind: DefKind,
        ty: Ty,
        mutable: bool,
        mode: Option<ParamMode>,
    ) -> DefId {
        let mut info = builtins::info(kind, &name.name, self.current);
        info.span = Some(name.span);
        info.node = Some(name.id);
        info.is_pub = false;
        info.mutable = mutable;
        info.param_mode = mode;
        let d = self.tables.add_def(info);
        self.tables.def_types.insert(d, ty.clone());
        self.record(name.id, &ty);
        self.tables.resolutions.insert(name.id, Res::Def(d));
        self.local_regions.insert(d, self.regions.clone());
        self.bind_existing(name, d);
        self.initialize_borrowed_callback(d);
        d
    }
    pub fn bind_existing(&mut self, name: &Ident, d: DefId) {
        if self.scopes.is_empty() {
            self.scopes.push(HashMap::new());
        }
        if self
            .scopes
            .last()
            .is_some_and(|s| s.contains_key(&name.name))
        {
            self.error(
                "E_SHADOW_SAME_BLOCK",
                name.span,
                format!("{} is already bound in this block", name.name),
            );
        } else if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.name.clone(), d);
        }
    }
    pub fn resolve_path(&mut self, path: &Path) -> Option<DefId> {
        let Some(first) = path.segments.first() else {
            self.error("E_UNRESOLVED_NAME", path.span, "empty path has no name");
            return None;
        };
        if builtins::primitive(&first.name.name).is_some()
            && self.lookup(&first.name.name).is_none()
        {
            self.tables
                .resolutions
                .insert(first.name.id, Res::Primitive);
            if let Some(last) = path.segments.get(1) {
                let d = self
                    .tables
                    .primitive_methods
                    .get(&(first.name.name.clone(), last.name.name.clone()))
                    .copied()
                    .or_else(|| {
                        if last.name.name == "default" {
                            self.default_method()
                        } else {
                            None
                        }
                    });
                if let Some(d) = d {
                    self.tables.resolutions.insert(path.id, Res::Def(d));
                    return Some(d);
                }
                self.error(
                    "E_NO_METHOD",
                    last.name.span,
                    format!(
                        "{} has no associated function {}",
                        first.name.name, last.name.name
                    ),
                );
            } else {
                self.error("E_NOT_CALLABLE", path.span, "primitive type is not a value");
            }
            return None;
        }
        let mut d = if first.name.name == "Self" {
            self.self_ty.as_ref().and_then(|t| {
                if let Ty::Adt { def, .. } = t {
                    Some(*def)
                } else {
                    None
                }
            })
        } else {
            self.lookup(&first.name.name)
        };
        if d.is_none() {
            // Lexical provision has conventional capability types, never ambient instances.
            if let Some(ty) = self.capability_name(&first.name.name) {
                let id = self.bind(&first.name, DefKind::Provided, ty, false, None);
                d = Some(id);
                if let Some(f) = self.current {
                    let names = self.required.entry(f).or_default();
                    if !names.contains(&first.name.name) {
                        names.push(first.name.name.clone());
                    }
                }
            }
        }
        let Some(mut d) = d else {
            self.error(
                "E_UNRESOLVED_NAME",
                path.span,
                format!("unresolved name {}", first.name.name),
            );
            return None;
        };
        self.tables.resolutions.insert(
            first.name.id,
            if first.name.name == "self" {
                Res::SelfValue(d)
            } else {
                Res::Def(d)
            },
        );
        for seg in path.segments.iter().skip(1) {
            let child = self
                .members
                .get(&d)
                .and_then(|m| m.get(&seg.name.name))
                .copied()
                .or_else(|| {
                    if seg.name.name == "default"
                        && matches!(
                            self.tables.def(d).kind,
                            DefKind::Record | DefKind::Enum | DefKind::Builtin
                        )
                    {
                        self.default_method()
                    } else {
                        None
                    }
                });
            let Some(child) = child else {
                self.error(
                    "E_UNRESOLVED_NAME",
                    seg.name.span,
                    format!(
                        "{} has no member {}",
                        self.tables.def(d).name,
                        seg.name.name
                    ),
                );
                return None;
            };
            if self.tables.def(d).kind == DefKind::Module
                && d != self.module
                && !self.tables.def(child).is_pub
            {
                self.error(
                    "E_PRIVATE_ITEM",
                    seg.name.span,
                    format!("{} is private", seg.name.name),
                );
                return None;
            }
            d = child;
            self.tables.resolutions.insert(seg.name.id, Res::Def(d));
        }
        self.tables.resolutions.insert(
            path.id,
            if first.name.name == "self" && path.segments.len() == 1 {
                Res::SelfValue(d)
            } else {
                Res::Def(d)
            },
        );
        Some(d)
    }
    pub fn resolve_value_path(&mut self, path: &Path) -> Option<DefId> {
        let mut d = self.resolve_path(path)?;
        if path.segments.len() == 1
            && self.tables.def(d).parent == Some(self.prelude)
            && matches!(self.tables.def(d).name.as_str(), "Closed" | "Cancelled")
        {
            if let Some((variant, _)) = self.tables.variants.get(&d).and_then(|vs| vs.first()) {
                d = *variant;
                self.tables.resolutions.insert(path.id, Res::Def(d));
                self.tables
                    .resolutions
                    .insert(path.segments[0].name.id, Res::Def(d));
            }
        }
        Some(d)
    }
    fn default_method(&self) -> Option<DefId> {
        let trait_def = self.members.get(&self.prelude)?.get("Default")?;
        self.members.get(trait_def)?.get("default").copied()
    }
    pub fn import(&mut self, import: &ImportDecl) {
        let path = import
            .module
            .iter()
            .map(|i| i.name.as_str())
            .collect::<Vec<_>>()
            .join(".");
        let Some(m) = self.tables.module_paths.get(&path).copied() else {
            if let Some(i) = import.module.first() {
                self.error(
                    "E_UNRESOLVED_NAME",
                    i.span,
                    format!(
                        "unknown module {path}; pass package paths to check_package_with_paths"
                    ),
                );
            }
            return;
        };
        match &import.kind {
            ImportKind::Alias(name) => self.import_name(name, m),
            ImportKind::Names(names) => {
                for name in names {
                    if let Some(d) = self
                        .members
                        .get(&m)
                        .and_then(|m| m.get(&name.name))
                        .copied()
                    {
                        if m != self.module && !self.tables.def(d).is_pub {
                            self.error(
                                "E_PRIVATE_ITEM",
                                name.span,
                                format!("{} is private", name.name),
                            );
                        } else {
                            self.import_name(name, d);
                        }
                    } else {
                        self.error(
                            "E_UNRESOLVED_NAME",
                            name.span,
                            format!("module {path} has no {}", name.name),
                        );
                    }
                }
            }
        }
    }
    fn import_name(&mut self, name: &Ident, d: DefId) {
        if self
            .members
            .get(&self.module)
            .is_some_and(|m| m.contains_key(&name.name))
        {
            self.error(
                "E_DUPLICATE_DEFINITION",
                name.span,
                format!("duplicate import {}", name.name),
            );
        } else {
            self.members
                .entry(self.module)
                .or_default()
                .insert(name.name.clone(), d);
            self.tables.resolutions.insert(name.id, Res::Def(d));
        }
    }
    pub fn capability_name(&self, name: &str) -> Option<Ty> {
        let ty = match name {
            "net" => "Net",
            "clock" => "Clock",
            "console" => "Console",
            "random" => "Random",
            "env" => "Env",
            "args" => "Args",
            "fs" => "Fs",
            _ => return None,
        };
        Some(self.builtin_ty(ty, vec![]))
    }
    pub fn type_node(&mut self, t: &Type) -> Ty {
        let ty = match &t.kind {
            TypeKind::Path(p) => {
                if p.segments.len() == 1 && p.segments[0].name.name == "Self" {
                    self.self_ty.clone().unwrap_or(Ty::SelfTy)
                } else if p.segments.len() == 1
                    && builtins::primitive(&p.segments[0].name.name).is_some()
                {
                    self.tables.resolutions.insert(p.id, Res::Primitive);
                    self.tables
                        .resolutions
                        .insert(p.segments[0].name.id, Res::Primitive);
                    builtins::primitive(&p.segments[0].name.name).unwrap_or(Ty::Error)
                } else if let Some(d) = self.resolve_path(p) {
                    if self.tables.def(d).kind == DefKind::Generic {
                        Ty::Param(d)
                    } else if let Some(alias) = self.aliases.get(&d) {
                        alias.clone()
                    } else if matches!(
                        self.tables.def(d).kind,
                        DefKind::Record
                            | DefKind::Enum
                            | DefKind::Resource
                            | DefKind::Builtin
                            | DefKind::Newtype
                            | DefKind::Refinement
                    ) {
                        let args = p
                            .segments
                            .last()
                            .map(|s| s.args.iter().map(|t| self.type_node(t)).collect::<Vec<_>>())
                            .unwrap_or_default();
                        let n = self.tables.generics.get(&d).map_or(0, Vec::len);
                        if args.len() != n {
                            self.error(
                                "E_ARITY",
                                t.span,
                                format!(
                                    "{} expects {n} type arguments, found {}",
                                    self.tables.def(d).name,
                                    args.len()
                                ),
                            );
                        }
                        Ty::adt(d, args)
                    } else {
                        self.error(
                            "E_TYPE_MISMATCH",
                            t.span,
                            format!("expected type, found {}", self.tables.def(d).name),
                        );
                        Ty::Error
                    }
                } else {
                    if p.segments.first().is_some_and(|s| s.name.name == "Fixed") {
                        self.unsupported(t.span, "Fixed");
                    }
                    Ty::Error
                }
            }
            TypeKind::Tuple(ts) => {
                if ts.is_empty() {
                    Ty::Unit
                } else {
                    Ty::Tuple(ts.iter().map(|t| self.type_node(t)).collect())
                }
            }
            TypeKind::View { mutable, elem } => Ty::View {
                mutable: *mutable,
                elem: Box::new(self.type_node(elem)),
            },
            TypeKind::Array { len, elem } => Ty::Array(*len, Box::new(self.type_node(elem))),
            TypeKind::Refined { inner, .. } => {
                self.type_node(inner);
                self.unsupported(t.span, "refinement");
                Ty::Error
            }
            TypeKind::Newtype(inner) => {
                self.type_node(inner);
                self.unsupported(t.span, "newtype");
                Ty::Error
            }
            TypeKind::Fn {
                is_async,
                params,
                param_modes,
                ret,
                effects,
                uses,
            } => {
                let mut bound = uses
                    .as_ref()
                    .map(|names| names.iter().map(|n| n.name.clone()).collect::<Vec<_>>());
                if let Some(names) = uses {
                    for name in names {
                        if self.capability_name(&name.name).is_none() {
                            self.error(
                                "E_UNRESOLVED_NAME",
                                name.span,
                                format!("unknown capability {}", name.name),
                            );
                        }
                    }
                }
                if let Some(bound) = &mut bound {
                    bound.sort();
                    bound.dedup();
                }
                Ty::Fn {
                    is_async: *is_async,
                    params: params.iter().map(|t| self.type_node(t)).collect(),
                    param_modes: param_modes.clone(),
                    ret: Box::new(ret.as_ref().map(|t| self.type_node(t)).unwrap_or(Ty::Unit)),
                    effects: self.row(effects.as_ref()),
                    uses: bound,
                }
            }
            TypeKind::At { inner, name } => {
                let inner = self.type_node(inner);
                if let Some(d) = self.lookup(&name.name) {
                    self.tables.resolutions.insert(name.id, Res::Def(d));
                    if self.adt_name(self.tables.def_types.get(&d).unwrap_or(&Ty::Error))
                        == Some("Region")
                        || self.tables.def(d).kind == DefKind::Region
                    {
                        Ty::Region {
                            inner: Box::new(inner),
                            region: d,
                        }
                    } else {
                        // Result annotations are validated by function_signature, where the input index is known.
                        inner
                    }
                } else {
                    self.error("E_VIEW_ORIGIN", name.span, format!("unknown view origin {}; return an index and let the caller slice, or copy", name.name));
                    Ty::Error
                }
            }
            TypeKind::Region { inner, region } => {
                let inner = self.type_node(inner);
                if let Some(d) = self.lookup(&region.name) {
                    self.tables.resolutions.insert(region.id, Res::Def(d));
                    if self.contains_resource_owner(&inner) {
                        self.error(
                            "E_RESOURCE_IN_REGION",
                            t.span,
                            "resource owners cannot be placed in a region",
                        );
                    }
                    Ty::Region {
                        inner: Box::new(inner),
                        region: d,
                    }
                } else {
                    self.error(
                        "E_UNRESOLVED_NAME",
                        region.span,
                        format!("unknown region {}", region.name),
                    );
                    Ty::Error
                }
            }
        };
        if matches!(
            self.adt_name(&ty),
            Some("Map" | "Set" | "HashMap" | "HashSet")
        ) {
            self.collection_types
                .push((self.current, ty.clone(), t.span));
        }
        if matches!(ty, Ty::Adt { .. }) {
            self.storable(&crate::check::calls::strip_region(&ty), t.span, false);
        }
        self.record(t.id, &ty);
        ty
    }
    pub fn row(&mut self, row: Option<&EffectRow>) -> EffectSet {
        let mut out = EffectSet::empty();
        if let Some(row) = row {
            for e in &row.effects {
                if let Some(e) = Effect::from_name(&e.name) {
                    out.insert(e);
                } else {
                    self.error(
                        "E_UNRESOLVED_NAME",
                        e.span,
                        format!("unknown effect {}", e.name),
                    );
                }
            }
            for e in &row.plus {
                if let Some(d) = self.lookup(&e.name) {
                    out.vars.push(d);
                    self.tables.resolutions.insert(e.id, Res::Def(d));
                } else {
                    self.error(
                        "E_UNRESOLVED_NAME",
                        e.span,
                        format!("unknown effect parameter {}", e.name),
                    );
                }
            }
        }
        out
    }
    pub fn generic_scope(&mut self, d: DefId) {
        let mut s = HashMap::new();
        for g in self.tables.generics.get(&d).into_iter().flatten() {
            s.insert(self.tables.def(*g).name.clone(), *g);
        }
        self.scopes.push(s);
    }
    pub fn decl(
        &mut self,
        kind: DefKind,
        name: &str,
        node: NodeId,
        span: Span,
        parent: DefId,
        is_pub: bool,
    ) -> DefId {
        let mut info = builtins::info(kind, name, Some(parent));
        info.node = Some(node);
        info.span = Some(span);
        info.is_pub = is_pub;
        let d = self.tables.add_def(info);
        self.items.insert(node, d);
        self.tables.resolutions.insert(node, Res::Def(d));
        if self
            .members
            .get(&parent)
            .is_some_and(|m| m.contains_key(name))
        {
            self.error(
                "E_DUPLICATE_DEFINITION",
                span,
                format!("duplicate definition {name}"),
            );
            self.state(d, ItemState::Invalid);
        } else {
            self.members
                .entry(parent)
                .or_default()
                .insert(name.into(), d);
        }
        d
    }
}

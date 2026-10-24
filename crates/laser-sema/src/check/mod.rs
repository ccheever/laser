mod specification;
use crate::{builtins, infer::Infer, tables::*, types::*};
use laser_core::{FileId, NodeId, Span, diag::Diagnostics};
use laser_syntax::ast::*;
use std::collections::{HashMap, HashSet};
mod access;
mod amendments;
mod authority;
mod blocks;
mod callable;
pub(crate) mod calls;
mod contracts;
mod expr;
mod numeric;
mod read_inference;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum StorageOrigin {
    Input { root: DefId, crossed: bool },
    Unknown,
}

#[derive(Clone)]
pub(crate) struct CallEdge {
    pub callee: DefId,
    pub span: Span,
    pub provided: Vec<String>,
    pub effect_args: HashMap<DefId, EffectSet>,
}
#[derive(Clone, Default)]
pub(crate) struct Flow {
    pub result_views: HashSet<DefId>,
    pub read: HashSet<DefId>,
    pub origins: HashMap<DefId, Vec<StorageOrigin>>,
    pub moved: HashSet<DefId>,
    pub partial_moves: HashSet<(DefId, Vec<String>)>,
    pub resources: HashSet<DefId>,
    pub resource_fields: HashSet<(DefId, Vec<String>)>,
    pub temporaries: HashMap<NodeId, Ty>,
    pub closure_origins: HashMap<DefId, Vec<NodeId>>,
    pub terminated: bool,
}
#[derive(Clone)]
pub(crate) struct Loop {
    pub label: Option<String>,
    pub def: Option<DefId>,
    pub ty: Ty,
    pub has_break: bool,
    pub expected: Option<Ty>,
    pub destination: DefId,
    pub values: Vec<NodeId>,
    pub exits: Vec<Flow>,
    pub clause_reads: Vec<(DefId, Vec<String>, Span)>,
}
pub(crate) struct Checker<'a> {
    #[cfg(test)]
    pub inference_budget: usize,
    pub contract_context: Option<bool>,
    pub contract_old: bool,
    pub predicate_owner: Option<DefId>,
    pub contract_entry_scopes: Option<Vec<HashMap<String, DefId>>>,
    pub postcondition_reads: HashMap<DefId, Vec<(DefId, Vec<String>, Span)>>,
    pub contract_exits: HashMap<DefId, Vec<Flow>>,
    pub loop_clause_reads: Option<Vec<(DefId, Vec<String>, Span)>>,
    pub update_borrows: Vec<(DefId, Vec<String>)>,
    pub pending_trait_bounds: Vec<(Option<DefId>, Ty, String, Span)>,
    pub pending_instances: Vec<(NodeId, Ty, Span, bool)>,
    pub read_capability_transfers: Vec<(DefId, DefId, Vec<String>, Span)>,
    pub collection_types: Vec<(Option<DefId>, Ty, Span)>,
    pub non_total: HashSet<DefId>,
    pub refinement_checks: Vec<(DefId, Span)>,
    pub trait_records: HashMap<DefId, DefId>,
    pub trait_impls: Vec<(DefId, Ty, Vec<DefId>, Span)>,
    pub pending_shapes: HashMap<DefId, (Path, Vec<ShapeField>, bool)>,
    pub storage_origins: HashMap<NodeId, Vec<StorageOrigin>>,
    pub tables: Tables,
    pub diags: &'a mut Diagnostics,
    pub prelude: DefId,
    pub module: DefId,
    pub members: HashMap<DefId, HashMap<String, DefId>>,
    pub scopes: Vec<HashMap<String, DefId>>,
    pub items: HashMap<NodeId, DefId>,
    pub infer: Infer,
    pub current: Option<DefId>,
    pub ret: Ty,
    pub self_ty: Option<Ty>,
    pub async_ok: bool,
    pub test: bool,
    pub ghost_context: bool,
    pub clause_context: bool,
    pub ghost_calls: Vec<(DefId, DefId, Span)>,
    pub clause_calls: Vec<(DefId, DefId, Span)>,
    pub specification_callbacks: HashMap<DefId, Vec<DefId>>,
    pub specification_indirect: HashSet<DefId>,
    pub flow: Flow,
    pub loops: Vec<Loop>,
    pub regions: Vec<DefId>,
    pub local_regions: HashMap<DefId, Vec<DefId>>,
    pub provided: Vec<String>,
    pub direct: HashMap<DefId, EffectSet>,
    pub calls: HashMap<DefId, Vec<CallEdge>>,
    pub required: HashMap<DefId, Vec<String>>,
    pub fn_insert: HashMap<DefId, Span>,
    pub node_owner: HashMap<NodeId, DefId>,
    pub capture_stack: Vec<(HashSet<DefId>, HashSet<DefId>)>,
    pub aliases: HashMap<DefId, Ty>,
    pub field_type_spans: HashMap<DefId, Span>,
    pub current_block: NodeId,
    pub pattern_view: bool,
    pub effect_checks: Vec<(NodeId, EffectSet, DefId, Span)>,
    pub closure_origins: HashMap<DefId, Vec<NodeId>>,
    pub view_use_ends: HashMap<DefId, u32>,
    pub view_temporary_ends: HashMap<NodeId, u32>,
    pub last_name_uses: HashMap<String, u32>,
    pub result_views: HashSet<NodeId>,
    pub read_captures: HashMap<NodeId, HashSet<DefId>>,
    pub captured_closures: HashMap<NodeId, Vec<NodeId>>,
    pub closure_functions: HashMap<NodeId, DefId>,
    pub closure_sources: HashMap<NodeId, Vec<NodeId>>,
    pub checked_escapes: HashSet<(NodeId, Span)>,
    pub allowed_awaits: HashSet<NodeId>,
    pub projecting: bool,
    pub closing_self: Option<DefId>,
    pub await_barrier: usize,
    pub cleanup_checks: Vec<(DefId, DefId, Span, String)>,
    pub test_probes: Vec<(DefId, Span, String)>,
    pub integer_ranges: HashMap<NodeId, (i128, i128)>,
    pub integer_bindings: HashMap<DefId, (i128, i128)>,
    pub callable_bindings: HashMap<DefId, Vec<Callable>>,
    pub callable_checks: Vec<(DefId, DefId, Vec<String>, Span)>,
    pub callable_bound_checks: Vec<(DefId, NodeId, Callable, Span)>,
    pub callable_erasures: Vec<(DefId, DefId, Span)>,
}
impl<'a> Checker<'a> {
    pub fn new(diags: &'a mut Diagnostics) -> Self {
        let mut tables = Tables::default();
        let prelude = builtins::register(&mut tables);
        let root = tables.add_def(builtins::info(DefKind::Module, "", None));
        tables.module_paths.insert("".into(), root);
        let mut members: HashMap<DefId, HashMap<String, DefId>> = HashMap::new();
        for (i, d) in tables.defs.iter().enumerate() {
            if let Some(p) = d.parent {
                if p == prelude && tables.method_receivers.contains_key(&DefId(i as u32)) {
                    continue;
                }
                if d.kind != DefKind::Generic && d.kind != DefKind::Param {
                    members
                        .entry(p)
                        .or_default()
                        .entry(d.name.clone())
                        .or_insert(DefId(i as u32));
                }
            }
        }
        for name in ["Some", "None", "Ok", "Err"] {
            if let Some((i, _)) = tables
                .defs
                .iter()
                .enumerate()
                .find(|(_, d)| d.kind == DefKind::Variant && d.name == name)
            {
                members
                    .entry(prelude)
                    .or_default()
                    .insert(name.into(), DefId(i as u32));
            }
        }
        Self {
            #[cfg(test)]
            inference_budget: crate::infer::INFERENCE_BUDGET,
            contract_context: None,
            contract_old: false,
            predicate_owner: None,
            contract_entry_scopes: None,
            postcondition_reads: HashMap::new(),
            contract_exits: HashMap::new(),
            loop_clause_reads: None,
            update_borrows: vec![],
            pending_trait_bounds: vec![],
            pending_instances: vec![],
            read_capability_transfers: vec![],
            collection_types: vec![],
            non_total: HashSet::new(),
            refinement_checks: vec![],
            trait_records: HashMap::new(),
            trait_impls: vec![],
            pending_shapes: HashMap::new(),
            storage_origins: HashMap::new(),
            tables,
            diags,
            prelude,
            module: root,
            members,
            scopes: vec![],
            items: HashMap::new(),
            infer: Infer::default(),
            current: None,
            ret: Ty::Unit,
            self_ty: None,
            async_ok: false,
            test: false,
            ghost_context: false,
            clause_context: false,
            ghost_calls: vec![],
            clause_calls: vec![],
            specification_callbacks: HashMap::new(),
            specification_indirect: HashSet::new(),
            flow: Flow::default(),
            loops: vec![],
            regions: vec![],
            local_regions: HashMap::new(),
            provided: vec![],
            direct: HashMap::new(),
            calls: HashMap::new(),
            required: HashMap::new(),
            fn_insert: HashMap::new(),
            node_owner: HashMap::new(),
            capture_stack: vec![],
            aliases: HashMap::new(),
            field_type_spans: HashMap::new(),
            current_block: NodeId::DUMMY,
            pattern_view: false,
            effect_checks: vec![],
            closure_origins: HashMap::new(),
            closure_functions: HashMap::new(),
            view_use_ends: HashMap::new(),
            view_temporary_ends: HashMap::new(),
            last_name_uses: HashMap::new(),
            result_views: HashSet::new(),
            read_captures: HashMap::new(),
            captured_closures: HashMap::new(),
            closure_sources: HashMap::new(),
            checked_escapes: HashSet::new(),
            allowed_awaits: HashSet::new(),
            projecting: false,
            closing_self: None,
            await_barrier: 0,
            cleanup_checks: vec![],
            test_probes: vec![],
            integer_ranges: HashMap::new(),
            integer_bindings: HashMap::new(),
            callable_bindings: HashMap::new(),
            callable_checks: vec![],
            callable_bound_checks: vec![],
            callable_erasures: vec![],
        }
    }
    pub fn read_declarations(mut self, files: &[File], paths: &[(FileId, String)]) -> Tables {
        self.prepare_declarations(files, paths);
        self.tables
    }
    fn prepare_declarations(
        &mut self,
        files: &[File],
        paths: &[(FileId, String)],
    ) -> HashMap<FileId, DefId> {
        let mut modules = HashMap::new();
        for f in files {
            let dir = paths
                .iter()
                .find(|(id, _)| *id == f.file)
                .map(|(_, p)| p.rsplit_once('/').map(|(d, _)| d).unwrap_or(""))
                .unwrap_or("");
            let m = self.module_for(dir);
            modules.insert(f.file, m);
            self.tables.resolutions.insert(f.id, Res::Def(m));
        }
        for f in files {
            self.module = modules[&f.file];
            for i in &f.items {
                self.declare(i, self.module);
            }
        }
        for f in files {
            self.module = modules[&f.file];
            for i in &f.items {
                if let ItemKind::Import(import) = &i.kind {
                    self.import(import);
                }
            }
        }
        for f in files {
            self.module = modules[&f.file];
            let systems = f.profile.as_ref().is_some_and(|a| {
                a.args
                    .iter()
                    .any(|a| matches!(a,AttrArg::Ident(i) if i.name=="systems"))
            });
            for i in &f.items {
                if !matches!(i.kind, ItemKind::Impl(_)) {
                    self.signature(i, systems);
                }
            }
        }
        for f in files {
            self.module = modules[&f.file];
            for i in &f.items {
                if matches!(i.kind, ItemKind::Impl(_)) {
                    self.signature(i, false);
                }
            }
        }
        self.finish_shapes();
        self.finalize_read_parameters(files);
        self.infer_read_methods(files);
        modules
    }
    pub fn package(mut self, files: &[File], paths: &[(FileId, String)]) -> Tables {
        let modules = self.prepare_declarations(files, paths);
        self.finish_adapters();
        self.finish_nominal_modes();
        self.check_containment();
        self.constants(files);
        for f in files {
            self.module = modules[&f.file];
            for i in &f.items {
                if !matches!(i.kind, ItemKind::Const(_)) {
                    self.body_item(i);
                }
            }
        }
        self.check_collection_types();
        self.finish_effects();
        self.finish_specification_effects();
        self.finish_refinements();
        self.finish_states();
        self.finish_interfaces();
        self.tables.calls = self
            .calls
            .iter()
            .map(|(owner, edges)| {
                (
                    *owner,
                    edges
                        .iter()
                        .filter(|edge| {
                            !self.ghost_calls.contains(&(*owner, edge.callee, edge.span))
                        })
                        .map(|edge| edge.callee)
                        .collect(),
                )
            })
            .collect();
        for (owner, callee, _) in &self.ghost_calls {
            self.tables
                .ghost_calls
                .entry(*owner)
                .or_default()
                .push(*callee);
        }
        for rule in [
            "types",
            "declared-effects",
            "capability-provision",
            "straight-line-moves",
            "containment",
            "region-escape",
            "resource-cleanup",
            "straight-line-closure-captures",
        ] {
            self.tables.enforcement.push(Enforcement {
                rule,
                mode: EnforcementMode::Static,
            });
        }
        for rule in [
            "view-across-await",
            "general-closure-escape",
            "await-in-expression",
        ] {
            self.tables.enforcement.push(Enforcement {
                rule,
                mode: EnforcementMode::Unsupported,
            });
        }
        for rule in [
            "shared-access-reservation",
            "iterator-invalidation",
            "integer-traps",
            "closed-resource-handles",
            "retention",
        ] {
            self.tables.enforcement.push(Enforcement {
                rule,
                mode: EnforcementMode::Dynamic,
            });
        }
        self.tables
    }
    pub fn error(&mut self, code: &'static str, span: Span, msg: impl Into<String>) {
        let msg = msg.into();
        self.diags.error(code, span, &msg);
        self.divergence_hint(code, span, &msg);
        if let Some(d) = self.current {
            self.state(d, ItemState::Invalid);
        }
    }
    pub fn unsupported(&mut self, span: Span, name: &str) {
        self.error(
            "E_UNSUPPORTED",
            span,
            format!("{name} is outside the v0 subset"),
        );
    }
    pub fn state(&mut self, d: DefId, state: ItemState) {
        if self.tables.item_states.get(&d) == Some(&ItemState::Invalid) {
            return;
        }
        self.tables.item_states.insert(d, state);
        if let Some(info) = self.tables.defs.get_mut(d.0 as usize) {
            info.state = Some(state);
        }
    }
    pub fn record(&mut self, id: NodeId, ty: &Ty) {
        if !ty.is_error() {
            self.tables.types.insert(id, ty.clone());
            if let Some(d) = self.current {
                self.node_owner.insert(id, d);
            }
        }
    }
    pub fn expect(&mut self, got: &Ty, want: &Ty, span: Span) -> Ty {
        if self.infer.exhausted {
            return Ty::Error;
        }
        let a = self.infer.resolve(got);
        let b = self.infer.resolve(want);
        if let (Ty::Fn { uses: actual, .. }, Ty::Fn { uses: bound, .. }) = (&a, &b) {
            if !crate::infer::authority_fits(actual, bound) {
                self.error("E_CAPTURE_AUTHORITY",span,format!("captured authority {:?} exceeds bound {:?}; widen the bound or pass the captured capability as an argument",actual,bound));
                return Ty::Error;
            }
        }
        if self.infer.assignable(&a, &b) {
            return self
                .infer
                .resolve(if matches!(a, Ty::Never | Ty::Fn { .. }) {
                    &a
                } else {
                    &b
                });
        }
        if self.infer.exhausted {
            return Ty::Error;
        }
        let code = if matches!(a, Ty::Region { .. }) && !matches!(b, Ty::Region { .. }) {
            "E_REGION_ESCAPE"
        } else if numeric(&a) && numeric(&b) {
            "E_IMPLICIT_CONVERSION"
        } else {
            "E_TYPE_MISMATCH"
        };
        let expected = self.show(&b);
        let found = self.show(&a);
        let message = if let Some(hint) = self.effect_row_mismatch(&a, &b) {
            format!("expected {expected}, found {found}; {hint}")
        } else if expected == found {
            format!(
                "incompatible types named {expected}; their declarations or type structure differ"
            )
        } else {
            format!("expected {expected}, found {found}")
        };
        self.error(code, span, message);
        Ty::Error
    }
    fn effect_row_mismatch(&mut self, got: &Ty, want: &Ty) -> Option<String> {
        let (
            Ty::Fn {
                effects: actual, ..
            },
            Ty::Fn {
                effects: expected,
                uses,
                ..
            },
        ) = (got, want)
        else {
            return None;
        };
        if actual == expected {
            return None;
        }
        // Isolate the effect row without changing inference. The expected
        // authority is substituted because a closure's `uses` is not resolved
        // at this point; a resolved authority mismatch is therefore reported
        // with this hint too (issues/20261023-effect-row-hint-authority.md).
        let mut same_row = got.clone();
        if let Ty::Fn {
            effects,
            uses: authority,
            ..
        } = &mut same_row
        {
            *effects = expected.clone();
            *authority = uses.clone();
        }
        if !self.infer.can_unify(&same_row, want) {
            return None;
        }
        let names = |row: &EffectSet| {
            row.effects
                .iter()
                .map(|e| e.name().to_string())
                .chain(row.vars.iter().map(|d| self.tables.def(*d).name.clone()))
                .collect::<Vec<_>>()
        };
        let widened = names(&actual.union(expected));
        let actual = names(actual);
        let expected = names(expected);
        let extra = actual
            .iter()
            .filter(|e| !expected.contains(e))
            .cloned()
            .collect::<Vec<_>>();
        let missing = expected
            .iter()
            .filter(|e| !actual.contains(e))
            .cloned()
            .collect::<Vec<_>>();
        let mut differences = Vec::new();
        if !extra.is_empty() {
            differences.push(format!(
                "extra effects in found row: {{{}}}",
                extra.join(", ")
            ));
        }
        if !missing.is_empty() {
            differences.push(format!(
                "missing effects in found row: {{{}}}",
                missing.join(", ")
            ));
        }
        // An annotation can widen a closure's row, but cannot erase body effects.
        let repair = if extra.is_empty() {
            format!(
                "annotate the closure's type with `! {{{}}}`",
                expected.join(", ")
            )
        } else {
            format!(
                "remove or handle {{{}}} in the closure, or widen the expected type's effect row to `! {{{}}}`",
                extra.join(", "),
                widened.join(", ")
            )
        };
        Some(format!(
            "function types differ only in their effect rows ({}); {repair}",
            differences.join("; ")
        ))
    }
    pub fn join_types(&mut self, a: &Ty, b: &Ty, span: Span) -> Ty {
        if let Some(joined) = self.infer.join(a, b) {
            joined
        } else {
            self.expect(a, b, span)
        }
    }
    pub fn effect(&mut self, e: Effect) {
        if let Some(d) = self.current {
            self.direct.entry(d).or_default().insert(e);
        }
    }
    pub fn builtin_ty(&self, name: &str, args: Vec<Ty>) -> Ty {
        self.members
            .get(&self.prelude)
            .and_then(|m| m.get(name))
            .map(|d| Ty::adt(*d, args))
            .unwrap_or(Ty::Error)
    }
    pub fn adt_name<'b>(&'b self, ty: &Ty) -> Option<&'b str> {
        if let Ty::Adt { def, .. } = ty {
            self.tables
                .defs
                .get(def.0 as usize)
                .map(|d| d.name.as_str())
        } else {
            None
        }
    }
    pub fn show(&self, ty: &Ty) -> String {
        match ty {
            Ty::Bool => "bool".into(),
            Ty::Int(k) => k.name().into(),
            Ty::Float(FloatKind::F32) => "f32".into(),
            Ty::Float(FloatKind::F64) => "f64".into(),
            Ty::Str => "string".into(),
            Ty::Bytes => "bytes".into(),
            Ty::Unit => "()".into(),
            Ty::Never => "Never".into(),
            Ty::Adt { def, args } => format!(
                "{}{}",
                self.tables.def(*def).name,
                if args.is_empty() {
                    String::new()
                } else {
                    format!(
                        "<{}>",
                        args.iter()
                            .map(|t| self.show(t))
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                }
            ),
            Ty::Param(d) => self.tables.def(*d).name.clone(),
            Ty::Tuple(ts) => format!(
                "({})",
                ts.iter()
                    .map(|t| self.show(t))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Ty::Region { inner, region } => format!(
                "{} @{}",
                self.show(inner),
                self.tables
                    .defs
                    .get(region.0 as usize)
                    .map(|d| d.name.as_str())
                    .unwrap_or("self")
            ),
            Ty::View { mutable, elem } => format!(
                "[]{}{}",
                if *mutable { "mut " } else { "" },
                self.show(elem)
            ),
            Ty::Fn {
                params,
                ret,
                effects,
                is_async,
                param_modes,
                uses,
            } => format!(
                "{}fn({}) -> {} ! {{{}}}{}",
                if *is_async { "async " } else { "" },
                params
                    .iter()
                    .enumerate()
                    .map(|(i, t)| format!(
                        "{}{}",
                        match param_modes.get(i) {
                            Some(ParamMode::Inout) => "inout ",
                            Some(ParamMode::Own) => "own ",
                            Some(ParamMode::Read) => "read ",
                            _ => "",
                        },
                        self.show(t)
                    ))
                    .collect::<Vec<_>>()
                    .join(", "),
                self.show(ret),
                effects
                    .effects
                    .iter()
                    .map(|e| e.name().to_string())
                    .chain(
                        effects
                            .vars
                            .iter()
                            .map(|d| self.tables.def(*d).name.clone())
                    )
                    .collect::<Vec<_>>()
                    .join(", "),
                uses.as_ref()
                    .map(|u| if u.is_empty() {
                        " uses {}".into()
                    } else {
                        format!(" uses {}", u.join(", "))
                    })
                    .unwrap_or_default()
            ),
            Ty::Infer(_) => "unknown".into(),
            Ty::Error => "<error>".into(),
            t => format!("{t:?}"),
        }
    }
}
pub(crate) fn numeric(t: &Ty) -> bool {
    matches!(t, Ty::Int(_) | Ty::Float(_))
}

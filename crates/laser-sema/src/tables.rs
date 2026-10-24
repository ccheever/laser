//! What sema knows after checking a package, keyed by `NodeId` and `DefId`.
//!
//! Pilot reads these tables beside the AST and never re-derives a fact sema
//! already established. Queries answer from them. Unknown entries mean the
//! node did not check; Pilot refuses to execute a closure containing one.
//! @ref LLP 0001.003#2-diagnostics-and-the-query-service — queries answer from checked facts

use std::collections::{HashMap, HashSet};

use laser_core::{NodeId, Span};
use laser_syntax::ast::{Form, ParamMode};

use crate::types::{EffectSet, Ty};

/// Identity of one declaration: an item, a parameter, a local, a field, a
/// variant, a generic parameter, a method, a module, or a builtin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DefId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DefKind {
    Module,
    Fn,
    /// A record type; `form` is in `DefInfo::form`.
    Record,
    Enum,
    Variant,
    Trait,
    Impl,
    Resource,
    Newtype,
    Refinement,
    /// An opaque builtin type (`List`, `Map`, `Clock`, …).
    Builtin,
    Const,
    Test,
    Field,
    Param,
    Local,
    Generic,
    /// A capability bound by `provide … as name`.
    Provided,
    /// A region bound by `region name { }`.
    Region,
    /// A loop label.
    Label,
}

/// Item completeness. @ref LLP 0001.002#33-item-states-and-holes
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemState {
    Complete,
    /// Body is `todo`, or a callee in its closure is.
    Incomplete,
    /// Diagnostics were reported on it.
    Invalid,
}

#[derive(Clone, Debug)]
pub struct DefInfo {
    pub kind: DefKind,
    pub name: String,
    /// `None` for builtins that have no source.
    pub span: Option<Span>,
    /// The declaring node, when there is one.
    pub node: Option<NodeId>,
    /// Enclosing module, impl, fn, or block declaration.
    pub parent: Option<DefId>,
    pub is_pub: bool,
    /// For records: the resolved sharing form after the profile default.
    pub form: Option<Form>,
    /// For `#[builtin("…")]` types and `#[intrinsic("…")]` functions: the
    /// name Pilot dispatches on.
    pub builtin: Option<String>,
    /// For params: the mode. Locals bound by `let mut` have `mutable`.
    pub param_mode: Option<ParamMode>,
    pub mutable: bool,
    /// For items with bodies.
    pub state: Option<ItemState>,
}

/// What a path or name resolved to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Res {
    Def(DefId),
    /// `self` inside a method, bound to this param def.
    SelfValue(DefId),
    /// A primitive type name (`i53`, `string`, …) used as a type.
    Primitive,
}

/// A function's checked signature, for calls and for queries.
#[derive(Clone, Debug)]
pub struct FnSig {
    pub def: DefId,
    pub is_async: bool,
    pub generics: Vec<DefId>,
    pub self_mode: Option<ParamMode>,
    pub params: Vec<(DefId, ParamMode, Ty)>,
    pub ret: Ty,
    /// Declared row, or inferred row for a private item.
    pub effects: EffectSet,
    /// Whether `effects` was declared in source or inferred.
    pub effects_declared: bool,
    pub uses: Vec<String>,
    pub uses_declared: bool,
}

/// Contract retained when a declaration becomes a first-class function value.
/// Parameter modes and lexical authority cannot be erased by copying a handle.
#[derive(Clone, Debug)]
pub struct Callable {
    pub sig: FnSig,
    pub type_args: Vec<(DefId, Ty)>,
    pub test_only: Option<String>,
}

/// How a method call resolved: which function, and the instantiation of
/// its generics (and of the receiver type's generics) at this call.
#[derive(Clone, Debug)]
pub struct MethodRes {
    pub fn_def: DefId,
    pub generic_args: Vec<Ty>,
    /// Frozen payload layers selected by lookup; zero passes the receiver itself.
    /// Dispatch must use this call-site fact, even for a method declared on Frozen.
    pub frozen_depth: usize,
    /// `true` when the receiver is passed `own`, `inout`, or by view.
    pub self_mode: Option<ParamMode>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CaptureMode {
    /// Copyable value duplicated into the closure.
    Copy,
    /// Owned value moved into the closure.
    Move,
    /// A view of the enclosing local; only legal in a non-escaping closure.
    View,
}

#[derive(Clone, Debug)]
pub struct ClosureInfo {
    pub captures: Vec<(DefId, CaptureMode)>,
    /// Stored, returned, or passed to an owned function type: must not
    /// capture views. @ref LLP 0001.002#45-functions-closures-and-effects
    pub escaping: bool,
    pub effects: EffectSet,
}

/// One rule and how v0 enforces it, reported on every run.
/// @ref LLP 0001.003#3-pilot — enforcement records
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enforcement {
    pub rule: &'static str,
    pub mode: EnforcementMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnforcementMode {
    Static,
    Dynamic,
    /// Pilot refuses programs that need this rule; `E_UNSUPPORTED` names it.
    Unsupported,
}

/// Runtime assertions; `olds` are call nodes whose arguments are entry snapshots.
#[derive(Clone, Debug, Default)]
pub struct Contract {
    pub requires: Vec<NodeId>,
    pub ensures: Vec<NodeId>,
    pub olds: Vec<NodeId>,
}

/// The one borrowed input named by a view result; None means the receiver.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewOrigin {
    pub parameter: Option<usize>,
    pub mode: ParamMode,
}

/// Acquired before exposing the call result, and retained through its last use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewLoan {
    pub backing: NodeId,
    pub mode: ParamMode,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Footprint {
    pub capabilities: Vec<String>,
    pub unknown: bool,
}

#[derive(Clone, Debug)]
pub struct ProjectionField {
    pub name: String,
    pub source: String,
    pub conversion: Option<DefId>,
    pub clone: bool,
}

#[derive(Clone, Debug)]
pub enum GeneratedBody {
    Projection {
        source: Ty,
        fields: Vec<ProjectionField>,
    },
    Patch {
        target: Ty,
        fields: Vec<String>,
        // LANE-STUB: Pilot's generated patch evaluator must use operations for
        // patch-name/target-name mapping, Set cloning, and nested conversions.
        operations: Vec<ProjectionField>,
    },
    Variant {
        variant: DefId,
    },
    TraitAdapter {
        receiver: Ty,
        methods: Vec<(String, DefId)>,
    },
}

/// Canonical, deterministic facet strings; presentation, never a cache key.
#[derive(Clone, Debug)]
pub struct InterfaceSummary {
    pub types_and_bounds: String,
    pub effects: String,
    pub requirements: String,
    pub ownership_and_access: String,
    pub callback_retention: String,
    pub authority: String,
    pub obligations: String,
}

impl InterfaceSummary {
    pub fn facets(&self) -> [(&'static str, &str); 7] {
        [
            ("types_and_bounds", &self.types_and_bounds),
            ("effects", &self.effects),
            ("requirements", &self.requirements),
            ("ownership_and_access", &self.ownership_and_access),
            ("callback_retention", &self.callback_retention),
            ("authority", &self.authority),
            ("obligations", &self.obligations),
        ]
    }
    /// Length-delimited UTF-8 facets in the RFC order, ready for the CLI's SHA-256.
    pub fn canonical(&self) -> String {
        self.facets()
            .iter()
            .map(|(name, value)| format!("{name}:{}:{value}\n", value.len()))
            .collect()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Tables {
    pub trait_adapters: HashMap<(DefId, Ty), DefId>,
    pub purity: HashMap<DefId, bool>,
    pub inferred_read_self: HashSet<DefId>,
    pub read_bindings: HashSet<DefId>,
    pub read_paths: HashSet<NodeId>,
    /// Returned expressions and tail blocks to their function, before lexical cleanup.
    pub view_returns: HashMap<NodeId, DefId>,
    pub view_origins: HashMap<DefId, ViewOrigin>,
    pub view_loans: HashMap<NodeId, ViewLoan>,
    /// Binding -> final enclosing statement; aliases retain their own view guard.
    pub view_binding_last_uses: HashMap<DefId, NodeId>,
    /// Unbound result call -> final enclosing statement that evaluates it.
    pub view_temporary_last_uses: HashMap<NodeId, NodeId>,
    pub expansions: HashMap<DefId, Vec<String>>,
    pub generated_bodies: HashMap<DefId, GeneratedBody>,
    pub projections: HashMap<DefId, Ty>,
    pub patches: HashMap<DefId, Ty>,
    pub from_impls: HashMap<(Ty, Ty), DefId>,
    pub try_conversion_args: HashMap<NodeId, Vec<Ty>>,
    pub try_conversions: HashMap<NodeId, DefId>,
    pub footprints: HashMap<DefId, Footprint>,
    pub summaries: HashMap<DefId, InterfaceSummary>,
    pub recoverable: HashSet<NodeId>,
    pub record_updates: HashMap<NodeId, DefId>,
    pub refinements: HashMap<DefId, NodeId>,
    pub newtype_inners: HashMap<DefId, Ty>,
    pub contracts: HashMap<DefId, Contract>,
    /// [inferred] Draft claims retained for evidence; never removes trap effects.
    pub trap_free: HashSet<DefId>,
    pub properties: HashSet<DefId>,
    pub ghost_bindings: HashSet<DefId>,
    pub must_discharge: HashSet<DefId>,
    pub defs: Vec<DefInfo>,
    /// Every path, name, and `self` occurrence.
    pub resolutions: HashMap<NodeId, Res>,
    /// Every expression, pattern, parameter, field, and type node.
    pub types: HashMap<NodeId, Ty>,
    pub fn_sigs: HashMap<DefId, FnSig>,
    /// Runtime direct and method call edges, including calls in contracts.
    pub calls: HashMap<DefId, Vec<DefId>>,
    /// Calls evaluated only when ghost execution is enabled.
    pub ghost_calls: HashMap<DefId, Vec<DefId>>,
    pub methods: HashMap<NodeId, MethodRes>,
    /// Record and enum field types by (type def, field name), after substitution
    /// is the caller's job; these are the declared types.
    pub fields: HashMap<DefId, Vec<(String, Ty)>>,
    /// Enum variants in declaration order: (variant def, payload types).
    pub variants: HashMap<DefId, Vec<(DefId, Vec<Ty>)>>,
    pub closures: HashMap<NodeId, ClosureInfo>,
    /// Possible callable contracts at a function-valued expression, including branch joins.
    pub callables: HashMap<NodeId, Vec<Callable>>,
    /// Expression nodes whose evaluation moves an owned value out of a place.
    pub moves: HashSet<NodeId>,
    /// `using` and resource bindings that must be closed at block end, by block.
    pub cleanups: HashMap<NodeId, Vec<DefId>>,
    pub item_states: HashMap<DefId, ItemState>,
    /// The `main` function, when the package has one.
    pub main: Option<DefId>,
    pub tests: Vec<DefId>,
    pub enforcement: Vec<Enforcement>,
    /// Declaration types include locals, whose binding nodes are useful to Pilot.
    pub def_types: HashMap<DefId, Ty>,
    pub generics: HashMap<DefId, Vec<DefId>>,
    pub bounds: HashMap<DefId, Vec<String>>,
    pub derives: HashMap<DefId, Vec<String>>,
    /// Receiver types are templates over the method's generics.
    pub method_receivers: HashMap<DefId, Ty>,
    pub primitive_methods: HashMap<(String, String), DefId>,
    pub module_paths: HashMap<String, DefId>,
}

impl Tables {
    pub fn def(&self, id: DefId) -> &DefInfo {
        &self.defs[id.0 as usize]
    }

    pub fn add_def(&mut self, info: DefInfo) -> DefId {
        let id = DefId(self.defs.len() as u32);
        self.defs.push(info);
        id
    }

    pub fn ty(&self, node: NodeId) -> Option<&Ty> {
        self.types.get(&node)
    }

    pub fn res(&self, node: NodeId) -> Option<Res> {
        self.resolutions.get(&node).copied()
    }
}

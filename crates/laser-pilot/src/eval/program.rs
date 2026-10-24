use crate::{
    fault::{RuntimeResult, Trap},
    value::*,
};
use laser_core::NodeId;
use laser_sema::{
    DefId, Tables,
    tables::{DefKind, ItemState},
};
use laser_syntax::ast::*;
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct Function {
    pub decl: std::sync::Arc<FnDecl>,
    pub intrinsic: Option<String>,
    pub owner: Option<String>,
    pub frame: std::sync::Arc<crate::place::FrameLayout>,
    pub params: Vec<(usize, ParamMode)>,
    pub call_modes: Vec<ParamMode>,
    pub self_mode: Option<ParamMode>,
    pub uses: Vec<String>,
}
#[derive(Clone)]
pub struct RecordInfo {
    pub name: String,
    pub fields: Vec<Field>,
    pub form: Form,
    pub resource: bool,
}

pub struct Program {
    pub tables: Tables,
    facts: super::facts::Facts,
    pub(super) layouts: super::layout::Layouts,
    // Shared so a call takes a handle, not a copy of the body's AST.
    pub functions: BTreeMap<DefId, std::sync::Arc<Function>>,
    pub names: BTreeMap<String, DefId>,
    pub records: BTreeMap<DefId, RecordInfo>,
    pub enums: BTreeMap<DefId, EnumDecl>,
    pub constants: BTreeMap<DefId, Expr>,
    pub contract_exprs: BTreeMap<NodeId, Expr>,
    pub tests: Vec<(String, Block, DefId)>,
    pub newtypes: BTreeMap<String, (DefId, Option<Expr>)>,
    pub patches: std::collections::BTreeSet<DefId>,
    pub newtype_types: BTreeMap<String, Type>,
}

impl Program {
    pub fn new(files: &[File], tables: &Tables) -> Self {
        Self::with_ghost(files, tables, false)
    }
    pub fn with_ghost(files: &[File], tables: &Tables, ghost: bool) -> Self {
        let layouts = super::layout::Layouts::new(files, tables, ghost);
        let facts = super::facts::Facts::new(tables, &layouts);
        let mut p = Self {
            tables: tables.clone(),
            layouts,
            facts,
            functions: BTreeMap::new(),
            names: BTreeMap::new(),
            records: BTreeMap::new(),
            enums: BTreeMap::new(),
            constants: BTreeMap::new(),
            contract_exprs: BTreeMap::new(),
            tests: vec![],
            newtypes: BTreeMap::new(),
            newtype_types: BTreeMap::new(),
            patches: Default::default(),
        };
        p.library_records();
        for file in files {
            let systems = file.profile.as_ref().is_some_and(|a| {
                a.args
                    .iter()
                    .any(|a| matches!(a,AttrArg::Ident(i) if i.name=="systems"))
            });
            for item in &file.items {
                p.item(item, None, if systems { Form::Value } else { Form::Object });
            }
        }
        p.patches.extend(tables.patches.keys().copied());
        p
    }
    pub fn configure_world(&self, world: &mut crate::world::World) {
        for name in [
            "Caps",
            "Response",
            "Request",
            "Box",
            "Scope",
            "Task",
            "Receipt",
            "RecoveryId",
            "Metadata",
            "Number",
            "Limits",
            "Resolver",
            "Timer",
            "Unresolved",
            "Instance",
            "Fault",
        ] {
            if let Some(def) = self.names.get(name) {
                world.type_defs.insert(name.into(), *def);
            }
        }
    }
    fn library_records(&mut self) {
        let span = laser_core::Span::new(laser_core::FileId(0), 0, 0);
        for (index, def) in self.tables.defs.iter().enumerate() {
            if !matches!(
                def.kind,
                DefKind::Record
                    | DefKind::Resource
                    | DefKind::Builtin
                    | DefKind::Enum
                    | DefKind::Fn
            ) {
                continue;
            }
            let id = DefId(index as u32);
            self.names.entry(def.name.clone()).or_insert(id);
            if let Some(fields) = self.tables.fields.get(&id) {
                let fields = fields
                    .iter()
                    .map(|(name, ty)| Field {
                        id: NodeId::DUMMY,
                        span,
                        name: synthetic_ident(name),
                        ty: source_type(ty, &self.tables),
                    })
                    .collect();
                self.records.insert(
                    id,
                    RecordInfo {
                        name: def.name.clone(),
                        fields,
                        form: def.form.unwrap_or(Form::Value),
                        resource: def.kind == DefKind::Resource,
                    },
                );
            }
        }
    }
    pub(super) fn item_def(&self, item: &Item) -> DefId {
        self.tables
            .defs
            .iter()
            .enumerate()
            .find(|(_, d)| {
                d.node == Some(item.id) || item.name().is_some_and(|n| d.node == Some(n.id))
            })
            .map(|(i, _)| DefId(i as u32))
            .unwrap_or(DefId(0x7000_0000u32.wrapping_add(item.id.0)))
    }
    pub(super) fn item(&mut self, item: &Item, owner: Option<String>, default: Form) {
        let def = self.item_def(item);
        if let Some(name) = item.name() {
            self.names.insert(
                owner
                    .as_ref()
                    .map(|o| format!("{o}.{}", name.name))
                    .unwrap_or_else(|| name.name.clone()),
                def,
            );
        }
        match &item.kind {
            ItemKind::Fn(decl) => {
                if let Some(contract) = self.tables.contracts.get(&def) {
                    let nodes: std::collections::BTreeSet<_> = contract
                        .requires
                        .iter()
                        .chain(&contract.ensures)
                        .chain(&contract.olds)
                        .copied()
                        .collect();
                    for clause in decl.requires.iter().chain(&decl.ensures) {
                        super::contracts::visit(clause, &mut |expr| {
                            if nodes.contains(&expr.id) {
                                self.contract_exprs.insert(expr.id, expr.clone());
                            }
                        });
                    }
                }
                let intrinsic = item
                    .attr("intrinsic")
                    .and_then(|a| a.args.first())
                    .and_then(|a| {
                        if let AttrArg::Str(_, s) = a {
                            Some(s.clone())
                        } else {
                            None
                        }
                    });
                let frame = self.layouts.frames[&decl.name.id].clone();
                let mut params: Vec<_> = decl
                    .self_param
                    .iter()
                    .map(|s| ("self", s.mode))
                    .chain(decl.params.iter().map(|p| (p.name.name.as_str(), p.mode)))
                    .map(|(name, mode)| (frame.index(name).unwrap(), mode))
                    .collect();
                let sig = self.tables.fn_sigs.get(&def);
                if let Some(sig) = sig {
                    let modes: Vec<_> = sig
                        .self_mode
                        .into_iter()
                        .chain(sig.params.iter().map(|(_, m, _)| *m))
                        .collect();
                    if modes.len() == params.len() {
                        for ((_, mode), checked) in params.iter_mut().zip(modes) {
                            *mode = checked;
                        }
                    }
                }
                let call_modes = sig
                    .map(|s| s.params.iter().map(|(_, m, _)| *m).collect())
                    .unwrap_or_else(|| decl.params.iter().map(|p| p.mode).collect());
                let self_mode = sig
                    .map(|s| s.self_mode)
                    .unwrap_or_else(|| decl.self_param.as_ref().map(|s| s.mode));
                let uses = sig
                    .map(|s| s.uses.clone())
                    .unwrap_or_else(|| decl.uses.iter().map(|i| i.name.clone()).collect());
                self.functions.insert(
                    def,
                    std::sync::Arc::new(Function {
                        decl: std::sync::Arc::new(decl.clone()),
                        intrinsic,
                        owner,
                        frame,
                        params,
                        call_modes,
                        self_mode,
                        uses,
                    }),
                );
            }
            ItemKind::Type(decl) => {
                if let Some(inner) = self.tables.newtype_inners.get(&def) {
                    let predicate = self.tables.refinements.get(&def).and_then(|node| {
                        let TypeDef::Alias(mut ty) = decl.def.clone() else {
                            return None;
                        };
                        loop {
                            match ty.kind {
                                TypeKind::Refined { pred, .. } if pred.id == *node => {
                                    return Some(*pred);
                                }
                                TypeKind::Newtype(inner) | TypeKind::Refined { inner, .. } => {
                                    ty = *inner
                                }
                                _ => return None,
                            }
                        }
                    });
                    self.newtypes
                        .insert(decl.name.name.clone(), (def, predicate));
                    self.newtype_types
                        .insert(decl.name.name.clone(), source_type(inner, &self.tables));
                }
                if let TypeDef::Record(fields) = &decl.def {
                    let form = self
                        .tables
                        .defs
                        .get(def.0 as usize)
                        .and_then(|d| d.form)
                        .or(decl.form)
                        .unwrap_or(default);
                    self.records.insert(
                        def,
                        RecordInfo {
                            name: decl.name.name.clone(),
                            fields: fields.clone(),
                            form,
                            resource: false,
                        },
                    );
                }
            }
            ItemKind::Resource(decl) => {
                self.records.insert(
                    def,
                    RecordInfo {
                        name: decl.name.name.clone(),
                        fields: decl.fields.clone(),
                        form: Form::Value,
                        resource: true,
                    },
                );
            }
            ItemKind::Enum(decl) => {
                self.enums.insert(def, decl.clone());
            }
            ItemKind::Const(c) => {
                self.constants.insert(def, c.value.clone());
            }
            ItemKind::Test(t) => self.tests.push((t.name.clone(), t.body.clone(), def)),
            ItemKind::Impl(i) => {
                let owner = type_name(&i.for_type);
                for item in &i.items {
                    if let ImplItem::Fn(item) = item {
                        self.item(item, Some(owner.clone()), default);
                    }
                }
            }
            _ => {}
        }
    }
    pub(super) fn node(&self, id: NodeId) -> &super::facts::Node {
        self.facts.node(id)
    }
    pub fn ty(&self, id: NodeId) -> Option<&laser_sema::Ty> {
        self.node(id).ty.as_ref()
    }
    pub fn resolved(&self, node: NodeId) -> Option<DefId> {
        self.node(node).resolved
    }
    pub fn builtin(&self, def: DefId) -> Option<&str> {
        self.tables
            .defs
            .get(def.0 as usize)
            .and_then(|d| d.builtin.as_deref())
            .or_else(|| {
                self.functions
                    .get(&def)
                    .and_then(|f| f.intrinsic.as_deref())
            })
    }
    pub fn state(&self, def: DefId) -> Option<ItemState> {
        self.tables
            .item_states
            .get(&def)
            .copied()
            .or_else(|| self.tables.defs.get(def.0 as usize).and_then(|d| d.state))
    }
    pub fn check_entry(&self, def: DefId) -> RuntimeResult<()> {
        if self.state(def) == Some(ItemState::Invalid) {
            return Err(Trap::unsupported("invalid checked item cannot execute"));
        }
        Ok(())
    }
    pub fn constructor_def(&self, def: DefId, payload: Vec<Value>) -> Option<Value> {
        let (def, variant) = self.def_variant(def)?;
        Some(Value::Enum {
            def,
            variant,
            payload,
        })
    }
    // Resolution apart from construction lets callers build the payload only
    // for a real constructor, rather than copying arguments on every call.
    pub fn def_variant(&self, def: DefId) -> Option<(DefId, usize)> {
        let info = self.tables.defs.get(def.0 as usize)?;
        if info.kind != DefKind::Variant {
            return None;
        }
        let parent = info.parent.or_else(|| {
            self.tables.defs.iter().enumerate().find_map(|(i, _)| {
                let parent = DefId(i as u32);
                self.tables
                    .variants
                    .get(&parent)?
                    .iter()
                    .any(|(v, _)| *v == def)
                    .then_some(parent)
            })
        })?;
        let variant = self
            .tables
            .variants
            .get(&parent)
            .and_then(|vs| vs.iter().position(|(v, _)| *v == def))
            .or_else(|| {
                self.enums
                    .get(&parent)?
                    .variants
                    .iter()
                    .position(|v| Some(v.name.name.as_str()) == info.name.rsplit('.').next())
            })?;
        if self.enums.contains_key(&parent) {
            return Some((parent, variant));
        }
        // Only prelude enums use Pilot's builtin identities; user enums stay nominal.
        let name = self.def_name(parent)?;
        let variant_name = info.name.rsplit('.').next()?;
        self.path_variant(&format!("{name}.{variant_name}"))
    }

    pub fn constructor_path(&self, path: &Path, payload: Vec<Value>) -> Option<Value> {
        let (def, variant) = self
            .resolved(path.id)
            .and_then(|def| self.def_variant(def))
            .or_else(|| self.path_variant(&path_name(path)))?;
        Some(Value::Enum {
            def,
            variant,
            payload,
        })
    }
    pub fn constructor(&self, path: &str, payload: Vec<Value>) -> Option<Value> {
        let (def, variant) = self.path_variant(path)?;
        Some(Value::Enum {
            def,
            variant,
            payload,
        })
    }
    pub fn path_variant(&self, path: &str) -> Option<(DefId, usize)> {
        let name = path.rsplit('.').next()?;
        let builtin = match name {
            "None" if !path.contains('.') || path == "Option.None" => Some((OPTION, 0)),
            "Some" if !path.contains('.') || path == "Option.Some" => Some((OPTION, 1)),
            "Ok" if !path.contains('.') || path == "Result.Ok" => Some((RESULT, 0)),
            "Err" if !path.contains('.') || path == "Result.Err" => Some((RESULT, 1)),
            "Closed" if path == "Closed.Closed" => Some((CLOSED, 0)),
            "Cancelled" if path == "Cancelled.Cancelled" => Some((CANCELLED, 0)),
            _ => None,
        }
        .or_else(|| {
            let (prefix, name) = path.rsplit_once('.')?;
            let (def, names) = match prefix {
                "NetError" => (
                    NET_ERROR,
                    &[
                        "Timeout",
                        "Refused",
                        "Cancelled",
                        "Closed",
                        "BadOrigin",
                        "Failed",
                    ][..],
                ),
                "Value" => (
                    JSON_VALUE,
                    &["Null", "Bool", "Number", "String", "Array", "Object"][..],
                ),
                "Fault" => (FAULT, &["Trapped", "Closed"][..]),
                "JsonError" => (JSON_ERROR, &["Syntax", "Limit", "Shape", "Inexact"][..]),
                "Patch" => (PATCH, &["Unchanged", "Set"][..]),
                "CollisionPolicy" => (COLLISION_POLICY, &["Reject", "KeepFirst", "KeepLast"][..]),
                "CollisionError" => (COLLISION_ERROR, &["DuplicateKey"][..]),
                "OpError" => (OP_ERROR, &["Failed", "Cancelled", "Unknown"][..]),
                "Resolution" => (RESOLUTION, &["Committed", "NotCommitted"][..]),
                "StatusQuery" => (STATUS_QUERY, &["Ask"][..]),
                "Uncertainty" => (UNCERTAINTY, &["Accepted"][..]),
                "FsError" => (
                    FS_ERROR,
                    &[
                        "NotFound",
                        "Denied",
                        "Exists",
                        "Escapes",
                        "NotADirectory",
                        "Io",
                    ][..],
                ),
                "Ordering" => (ORDERING, &["Less", "Equal", "Greater"][..]),
                "Utf8Error" => (UTF8_ERROR, &["InvalidAt"][..]),
                _ => return None,
            };
            Some((def, names.iter().position(|n| *n == name)?))
        });
        if builtin.is_some() {
            return builtin;
        }
        for (def, en) in &self.enums {
            let Some(name) = path
                .strip_prefix(en.name.name.as_str())
                .and_then(|rest| rest.strip_prefix('.'))
            else {
                continue;
            };
            if let Some(variant) = en.variants.iter().position(|v| v.name.name == name) {
                return Some((*def, variant));
            }
        }
        None
    }
    pub fn variant_name(&self, def: DefId, variant: usize) -> String {
        if let Some(en) = self.enums.get(&def) {
            if let Some(v) = en.variants.get(variant) {
                return format!("{}.{}", en.name.name, v.name.name);
            }
        }
        let names: &[&str] = match def {
            OPTION => &["None", "Some"],
            RESULT => &["Ok", "Err"],
            NET_ERROR => &[
                "Timeout",
                "Refused",
                "Cancelled",
                "Closed",
                "BadOrigin",
                "Failed",
            ],
            CLOSED => &["Closed"],
            CANCELLED => &["Cancelled"],
            ORDERING => &["Less", "Equal", "Greater"],
            UTF8_ERROR => &["InvalidAt"],
            PATCH => &["Unchanged", "Set"],
            COLLISION_POLICY => &["Reject", "KeepFirst", "KeepLast"],
            COLLISION_ERROR => &["DuplicateKey"],
            OP_ERROR => &["Failed", "Cancelled", "Unknown"],
            RESOLUTION => &["Committed", "NotCommitted"],
            STATUS_QUERY => &["Ask"],
            UNCERTAINTY => &["Accepted"],
            FS_ERROR => &[
                "NotFound",
                "Denied",
                "Exists",
                "Escapes",
                "NotADirectory",
                "Io",
            ],
            JSON_VALUE => &["Null", "Bool", "Number", "String", "Array", "Object"],
            FAULT => &["Trapped", "Closed"],
            JSON_ERROR => &["Syntax", "Limit", "Shape", "Inexact"],
            _ => &[],
        };
        format!(
            "{}.{}",
            enum_name(def),
            names.get(variant).copied().unwrap_or("?")
        )
    }
    pub fn def_name(&self, def: DefId) -> Option<&str> {
        self.tables
            .defs
            .get(def.0 as usize)
            .map(|d| d.name.as_str())
            .or_else(|| {
                self.names
                    .iter()
                    .find(|(_, d)| **d == def)
                    .map(|(n, _)| n.as_str())
            })
    }
    pub fn synthetic_param(&self, parent: DefId, name: &str) -> Option<DefId> {
        self.tables.defs.iter().enumerate().find_map(|(i, d)| {
            (d.kind == DefKind::Param
                && d.node.is_none()
                && d.parent == Some(parent)
                && d.name == name)
                .then_some(DefId(i as u32))
        })
    }
    pub fn binding_name(&self, def: DefId) -> Option<String> {
        let info = self.tables.defs.get(def.0 as usize)?;
        Some(if self.source_less_param(def) {
            format!("$def{}", def.0)
        } else {
            info.name.clone()
        })
    }
    /// An ensures result must not alias a real parameter also named result,
    /// so sema's source-less parameters bind under `$def<id>`.
    pub fn source_less_param(&self, def: DefId) -> bool {
        self.tables
            .defs
            .get(def.0 as usize)
            .is_some_and(|info| info.kind == DefKind::Param && info.node.is_none())
    }
    pub fn is_local(&self, def: DefId) -> bool {
        self.tables.defs.get(def.0 as usize).is_some_and(|d| {
            matches!(
                d.kind,
                DefKind::Local | DefKind::Param | DefKind::Provided | DefKind::Region
            )
        })
    }
}

pub fn path_name(path: &Path) -> String {
    path.segments
        .iter()
        .map(|s| s.name.name.as_str())
        .collect::<Vec<_>>()
        .join(".")
}
pub fn type_name(ty: &Type) -> String {
    match &ty.kind {
        TypeKind::Path(p) => path_name(p),
        TypeKind::Region { inner, .. }
        | TypeKind::Newtype(inner)
        | TypeKind::Refined { inner, .. } => type_name(inner),
        _ => String::new(),
    }
}

fn synthetic_ident(name: &str) -> Ident {
    Ident {
        id: NodeId::DUMMY,
        span: laser_core::Span::new(laser_core::FileId(0), 0, 0),
        name: name.into(),
    }
}
fn named_type(name: &str) -> Type {
    let span = laser_core::Span::new(laser_core::FileId(0), 0, 0);
    Type {
        id: NodeId::DUMMY,
        span,
        kind: TypeKind::Path(Path {
            id: NodeId::DUMMY,
            span,
            segments: vec![PathSegment {
                name: synthetic_ident(name),
                args: vec![],
            }],
        }),
    }
}
fn source_type(ty: &laser_sema::Ty, tables: &Tables) -> Type {
    use laser_sema::Ty;
    match ty {
        Ty::Int(k) => named_type(k.name()),
        Ty::Bool => named_type("bool"),
        Ty::Str => named_type("string"),
        Ty::Bytes => named_type("bytes"),
        Ty::Float(_) => named_type("f64"),
        Ty::Unit => named_type("()"),
        Ty::Tuple(xs) => Type {
            id: NodeId::DUMMY,
            span: laser_core::Span::new(laser_core::FileId(0), 0, 0),
            kind: TypeKind::Tuple(xs.iter().map(|t| source_type(t, tables)).collect()),
        },
        Ty::Adt { def, args } => {
            let mut ty = named_type(
                tables
                    .defs
                    .get(def.0 as usize)
                    .map(|d| d.name.as_str())
                    .unwrap_or("<unknown>"),
            );
            if let TypeKind::Path(p) = &mut ty.kind {
                p.segments[0].args = args.iter().map(|t| source_type(t, tables)).collect();
            }
            ty
        }
        Ty::Region { inner, .. } => source_type(inner, tables),
        _ => named_type("<unsupported>"),
    }
}

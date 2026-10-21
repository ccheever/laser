use crate::{
    fault::{RuntimeResult, Trap},
    value::*,
};
use laser_core::NodeId;
use laser_sema::{
    DefId, Tables,
    tables::{DefKind, ItemState, Res},
};
use laser_syntax::ast::*;
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct Function {
    pub decl: FnDecl,
    pub intrinsic: Option<String>,
    pub owner: Option<String>,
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
    pub functions: BTreeMap<DefId, Function>,
    pub names: BTreeMap<String, DefId>,
    pub records: BTreeMap<DefId, RecordInfo>,
    pub enums: BTreeMap<DefId, EnumDecl>,
    pub constants: BTreeMap<DefId, Expr>,
    pub tests: Vec<(String, Block, DefId)>,
}

impl Program {
    pub fn new(files: &[File], tables: &Tables) -> Self {
        let mut p = Self {
            tables: tables.clone(),
            functions: BTreeMap::new(),
            names: BTreeMap::new(),
            records: BTreeMap::new(),
            enums: BTreeMap::new(),
            constants: BTreeMap::new(),
            tests: vec![],
        };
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
        p
    }
    fn def_for(&self, item: &Item) -> DefId {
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
    fn item(&mut self, item: &Item, owner: Option<String>, default: Form) {
        let def = self.def_for(item);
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
                self.functions.insert(
                    def,
                    Function {
                        decl: decl.clone(),
                        intrinsic,
                        owner,
                    },
                );
            }
            ItemKind::Type(decl) => {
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
    pub fn resolved(&self, node: NodeId) -> Option<DefId> {
        match self.tables.res(node) {
            Some(Res::Def(d) | Res::SelfValue(d)) => Some(d),
            _ => None,
        }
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
    pub fn constructor(&self, path: &str, payload: Vec<Value>) -> Option<Value> {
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
                    &["Timeout", "Refused", "Cancelled", "Closed", "Failed"][..],
                ),
                "Ordering" => (ORDERING, &["Less", "Equal", "Greater"][..]),
                "Utf8Error" => (UTF8_ERROR, &["InvalidAt"][..]),
                _ => return None,
            };
            Some((def, names.iter().position(|n| *n == name)?))
        });
        if let Some((def, variant)) = builtin {
            return Some(Value::Enum {
                def,
                variant,
                payload,
            });
        }
        for (def, en) in &self.enums {
            if let Some(variant) = en
                .variants
                .iter()
                .position(|v| path == format!("{}.{}", en.name.name, v.name.name))
            {
                return Some(Value::Enum {
                    def: *def,
                    variant,
                    payload,
                });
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
            NET_ERROR => &["Timeout", "Refused", "Cancelled", "Closed", "Failed"],
            CLOSED => &["Closed"],
            CANCELLED => &["Cancelled"],
            ORDERING => &["Less", "Equal", "Greater"],
            UTF8_ERROR => &["InvalidAt"],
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

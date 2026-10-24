//! The trusted library signature table mirrors `std/prelude.lsr` independently
//! of the user parser, so checking bodies never depends on parsing the prelude.
//! @ref LLP 0007#summary — library decision
use crate::builtins_data::register_functions;
use crate::{tables::*, types::*};
use laser_syntax::ast::{Form, ParamMode};
use std::collections::HashMap;

pub(crate) fn info(kind: DefKind, name: &str, parent: Option<DefId>) -> DefInfo {
    DefInfo {
        kind,
        name: name.into(),
        span: None,
        node: None,
        parent,
        is_pub: true,
        form: None,
        builtin: None,
        param_mode: None,
        mutable: false,
        state: None,
    }
}
pub fn register(tables: &mut Tables) -> DefId {
    let root = tables.add_def(info(DefKind::Module, "prelude", None));
    let mut b = Builder {
        tables,
        root,
        names: HashMap::new(),
    };
    for (name, generics, form, builtin, kind) in [
        ("Slice", "", Form::Value, "slice", DefKind::Builtin),
        ("Cursor", "", Form::Value, "cursor", DefKind::Builtin),
        (
            "Instance",
            "Req,Resp",
            Form::Value,
            "instance",
            DefKind::Resource,
        ),
        ("Fault", "", Form::Value, "", DefKind::Enum),
        ("Option", "T", Form::Value, "", DefKind::Enum),
        ("Result", "T,E", Form::Value, "", DefKind::Enum),
        ("Patch", "T", Form::Value, "", DefKind::Enum),
        ("CollisionPolicy", "", Form::Value, "", DefKind::Enum),
        ("CollisionError", "K", Form::Value, "", DefKind::Enum),
        ("OpError", "E", Form::Value, "", DefKind::Enum),
        ("FsError", "", Form::Value, "", DefKind::Enum),
        ("StatusQuery", "", Form::Value, "", DefKind::Enum),
        ("Resolution", "", Form::Value, "", DefKind::Enum),
        ("Uncertainty", "", Form::Value, "", DefKind::Enum),
        ("JsonError", "", Form::Value, "", DefKind::Enum),
        ("Value", "", Form::Value, "", DefKind::Enum),
        ("Ordering", "", Form::Value, "", DefKind::Enum),
        ("Closed", "", Form::Value, "", DefKind::Enum),
        ("Cancelled", "", Form::Value, "", DefKind::Enum),
        ("NetError", "", Form::Value, "", DefKind::Enum),
        ("Utf8Error", "", Form::Value, "", DefKind::Enum),
        ("List", "T", Form::Value, "list", DefKind::Builtin),
        ("Map", "K,V", Form::Value, "map", DefKind::Builtin),
        ("Set", "T", Form::Value, "set", DefKind::Builtin),
        ("HashMap", "K,V", Form::Value, "hashmap", DefKind::Builtin),
        ("HashSet", "T", Form::Value, "hashset", DefKind::Builtin),
        ("Range", "T", Form::Value, "range", DefKind::Builtin),
        ("Frozen", "T", Form::Frozen, "frozen", DefKind::Builtin),
        ("Box", "T", Form::Object, "box", DefKind::Record),
        ("Region", "", Form::Value, "region", DefKind::Builtin),
        ("Handle", "R", Form::Value, "handle", DefKind::Builtin),
        ("Future", "T", Form::Value, "future", DefKind::Builtin),
        ("Scope", "", Form::Value, "scope", DefKind::Resource),
        ("Task", "T", Form::Value, "task", DefKind::Resource),
        ("Timer", "", Form::Value, "timer", DefKind::Resource),
        (
            "Unresolved",
            "",
            Form::Value,
            "unresolved",
            DefKind::Resource,
        ),
        ("Resolver", "", Form::Value, "resolver", DefKind::Resource),
        ("Caps", "", Form::Value, "caps", DefKind::Record),
        ("Clock", "", Form::Value, "clock", DefKind::Builtin),
        ("Net", "", Form::Value, "net", DefKind::Builtin),
        ("Console", "", Form::Value, "console", DefKind::Builtin),
        ("Random", "", Form::Value, "random", DefKind::Builtin),
        ("Env", "", Form::Value, "env", DefKind::Builtin),
        ("Args", "", Form::Value, "args", DefKind::Builtin),
        ("Fs", "", Form::Value, "fs", DefKind::Builtin),
        ("Dir", "", Form::Value, "dir", DefKind::Builtin),
        (
            "HttpClient",
            "",
            Form::Value,
            "httpclient",
            DefKind::Builtin,
        ),
        ("json", "", Form::Value, "json", DefKind::Builtin),
        ("Metadata", "", Form::Frozen, "", DefKind::Record),
        ("Receipt", "", Form::Frozen, "", DefKind::Record),
        ("RecoveryId", "", Form::Frozen, "", DefKind::Record),
        ("Number", "", Form::Frozen, "", DefKind::Record),
        ("Limits", "", Form::Frozen, "", DefKind::Record),
        ("Request", "", Form::Frozen, "", DefKind::Record),
        ("Response", "", Form::Frozen, "", DefKind::Record),
    ] {
        let mut d = info(kind, name, Some(root));
        d.form = Some(form);
        if !builtin.is_empty() {
            d.builtin = Some(builtin.into());
        }
        let id = b.tables.add_def(d);
        b.names.insert(name.into(), id);
        let gs = b.generics(id, generics);
        b.tables.generics.insert(id, gs.clone());
        b.tables
            .def_types
            .insert(id, Ty::adt(id, gs.into_iter().map(Ty::Param).collect()));
    }
    for name in [
        "From", "Eq", "Ord", "Clone", "Debug", "Display", "Default", "Hash", "Schema",
    ] {
        let d = b.tables.add_def(info(DefKind::Trait, name, Some(root)));
        b.names.insert(name.into(), d);
    }
    let from = b.names["From"];
    let gs = b.generics(from, "T");
    b.tables.generics.insert(from, gs);
    for (owner, fields) in [
        ("Box", vec![("value", "T")]),
        (
            "Caps",
            vec![
                ("clock", "Clock"),
                ("random", "Random"),
                ("env", "Env"),
                ("args", "Args"),
                ("fs", "Fs"),
                ("net", "Net"),
                ("console", "Console"),
            ],
        ),
        (
            "Request",
            vec![
                ("method", "string"),
                ("origin", "string"),
                ("path", "string"),
                ("body", "bytes"),
            ],
        ),
        ("Response", vec![("status", "i53"), ("body", "bytes")]),
        ("Receipt", vec![("status", "i53"), ("body", "bytes")]),
        ("Metadata", vec![("size", "size"), ("is_dir", "bool")]),
        ("RecoveryId", vec![("id", "string")]),
        ("Number", vec![("lexeme", "string")]),
        (
            "Limits",
            vec![
                ("max_bytes", "size"),
                ("max_depth", "size"),
                ("max_work", "size"),
            ],
        ),
    ] {
        b.fields(owner, &fields);
    }
    for (owner, name, fields) in [
        ("Fault", "Closed", vec![]),
        (
            "Fault",
            "Trapped",
            vec![
                ("code", "string"),
                ("message", "string"),
                ("abandoned", "List<RecoveryId>"),
            ],
        ),
        ("Option", "None", vec![]),
        ("Option", "Some", vec![("0", "T")]),
        ("Result", "Ok", vec![("0", "T")]),
        ("Result", "Err", vec![("0", "E")]),
        ("Patch", "Unchanged", vec![]),
        ("Patch", "Set", vec![("0", "T")]),
        ("CollisionPolicy", "Reject", vec![]),
        ("CollisionPolicy", "KeepFirst", vec![]),
        ("CollisionPolicy", "KeepLast", vec![]),
        ("CollisionError", "DuplicateKey", vec![("0", "K")]),
        ("OpError", "Failed", vec![("0", "E")]),
        ("OpError", "Cancelled", vec![]),
        ("OpError", "Unknown", vec![("0", "Unresolved")]),
        ("StatusQuery", "Ask", vec![]),
        ("Resolution", "Committed", vec![]),
        ("Resolution", "NotCommitted", vec![]),
        ("Uncertainty", "Accepted", vec![("reason", "string")]),
        ("FsError", "NotFound", vec![]),
        ("FsError", "Denied", vec![]),
        ("FsError", "Exists", vec![]),
        ("FsError", "Escapes", vec![]),
        ("FsError", "NotADirectory", vec![]),
        ("FsError", "Io", vec![("message", "string")]),
        ("JsonError", "Syntax", vec![("offset", "size")]),
        ("JsonError", "Limit", vec![("what", "string")]),
        (
            "JsonError",
            "Shape",
            vec![("path", "string"), ("expected", "string")],
        ),
        ("JsonError", "Inexact", vec![]),
        ("Value", "Null", vec![]),
        ("Value", "Bool", vec![("0", "bool")]),
        ("Value", "Number", vec![("0", "Number")]),
        ("Value", "String", vec![("0", "string")]),
        ("Value", "Array", vec![("0", "List<Value>")]),
        ("Value", "Object", vec![("0", "List<(string, Value)>")]),
        ("Ordering", "Less", vec![]),
        ("Ordering", "Equal", vec![]),
        ("Ordering", "Greater", vec![]),
        ("Closed", "Closed", vec![]),
        ("Cancelled", "Cancelled", vec![]),
        ("NetError", "Timeout", vec![]),
        ("NetError", "Refused", vec![]),
        ("NetError", "Cancelled", vec![]),
        ("NetError", "Closed", vec![]),
        ("NetError", "BadOrigin", vec![]),
        ("NetError", "Failed", vec![("message", "string")]),
        ("Utf8Error", "InvalidAt", vec![("offset", "size")]),
    ] {
        b.variant(owner, name, &fields);
    }
    for (name, bounds) in [
        ("Map", vec!["Ord"]),
        ("Set", vec!["Ord"]),
        ("HashMap", vec!["Hash", "Eq"]),
        ("HashSet", vec!["Hash", "Eq"]),
    ] {
        let generic = b.tables.generics[&b.names[name]][0];
        b.tables
            .bounds
            .insert(generic, bounds.into_iter().map(str::to_string).collect());
    }
    b.tables.must_discharge.insert(b.names["Unresolved"]);
    register_functions(&mut b);
    b.integer_methods();
    root
}
pub(crate) struct Builder<'a> {
    pub tables: &'a mut Tables,
    root: DefId,
    names: HashMap<String, DefId>,
}
impl Builder<'_> {
    fn generics(&mut self, parent: DefId, names: &str) -> Vec<DefId> {
        names
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| {
                let (name, bounds) = s.trim().split_once(':').unwrap_or((s.trim(), ""));
                let d = self
                    .tables
                    .add_def(info(DefKind::Generic, name.trim(), Some(parent)));
                self.tables.bounds.insert(
                    d,
                    bounds
                        .split('+')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                        .collect(),
                );
                d
            })
            .collect()
    }
    fn vars(&self, owner: DefId) -> HashMap<String, DefId> {
        self.tables
            .generics
            .get(&owner)
            .into_iter()
            .flatten()
            .map(|id| (self.tables.def(*id).name.clone(), *id))
            .collect()
    }
    fn ty(&self, s: &str, vars: &HashMap<String, DefId>, self_ty: &Ty) -> Ty {
        let s = s.trim();
        if s == "Self" {
            return self_ty.clone();
        }
        if let Some(d) = vars.get(s) {
            return Ty::Param(*d);
        }
        if let Some(t) = primitive(s) {
            return t;
        }
        if let Some(t) = s.strip_suffix(" @self") {
            if t.starts_with("[]") {
                return self.ty(t, vars, self_ty);
            }
            return Ty::Region {
                inner: Box::new(self.ty(t, vars, self_ty)),
                region: DefId(u32::MAX),
            };
        }
        if let Some(t) = s.strip_suffix(" @r") {
            return Ty::Region {
                inner: Box::new(self.ty(t, vars, self_ty)),
                region: DefId(u32::MAX),
            };
        }
        if let Some(s) = s.strip_prefix("[]") {
            let (mutable, elem) = s
                .strip_prefix("mut ")
                .map(|s| (true, s))
                .unwrap_or((false, s));
            return Ty::View {
                mutable,
                elem: Box::new(self.ty(elem, vars, self_ty)),
            };
        }
        if let Some(s) = s.strip_prefix("fn(") {
            let mut depth = 1;
            let end = s
                .char_indices()
                .find_map(|(i, c)| {
                    if c == '(' {
                        depth += 1;
                    }
                    if c == ')' {
                        depth -= 1;
                    }
                    (depth == 0).then_some(i)
                })
                .unwrap();
            let ps = split(&s[..end]);
            let rest = s[end + 1..].trim();
            let (ret, row) = rest.split_once(" ! ").unwrap_or((rest, ""));
            let effects = EffectSet {
                effects: row
                    .trim_matches(['{', '}'])
                    .split(',')
                    .filter_map(|s| Effect::from_name(s.trim()))
                    .collect(),
                vars: vec![],
            };
            let modes = ps
                .iter()
                .map(|p| {
                    if p.starts_with("inout ") {
                        ParamMode::Inout
                    } else if p.starts_with("own ") {
                        ParamMode::Own
                    } else {
                        ParamMode::Default
                    }
                })
                .collect();
            return Ty::Fn {
                is_async: false,
                params: ps
                    .iter()
                    .map(|p| {
                        self.ty(
                            p.strip_prefix("inout ")
                                .or_else(|| p.strip_prefix("own "))
                                .unwrap_or(p),
                            vars,
                            self_ty,
                        )
                    })
                    .collect(),
                param_modes: modes,
                ret: Box::new(self.ty(ret.strip_prefix("-> ").unwrap_or("()"), vars, self_ty)),
                effects,
                uses: None,
            };
        }
        if s.starts_with('(') && s.ends_with(')') {
            return Ty::Tuple(
                split(&s[1..s.len() - 1])
                    .iter()
                    .map(|t| self.ty(t, vars, self_ty))
                    .collect(),
            );
        }
        let (name, args) = if let Some((name, args)) = s.split_once('<') {
            (name, split(args.strip_suffix('>').unwrap_or(args)))
        } else {
            (s, vec![])
        };
        self.names
            .get(name)
            .map(|d| Ty::adt(*d, args.iter().map(|s| self.ty(s, vars, self_ty)).collect()))
            .unwrap_or(Ty::Error)
    }
    fn fields(&mut self, owner: &str, fields: &[(&str, &str)]) {
        let d = self.names[owner];
        let vars = self.vars(d);
        let st = self.tables.def_types[&d].clone();
        let fs = fields
            .iter()
            .map(|(n, t)| ((*n).to_string(), self.ty(t, &vars, &st)))
            .collect::<Vec<_>>();
        for (n, t) in &fs {
            let f = self.tables.add_def(info(DefKind::Field, n, Some(d)));
            self.tables.def_types.insert(f, t.clone());
        }
        self.tables.fields.insert(d, fs);
    }
    fn variant(&mut self, owner: &str, name: &str, fields: &[(&str, &str)]) {
        let parent = self.names[owner];
        let d = self
            .tables
            .add_def(info(DefKind::Variant, name, Some(parent)));
        let vars = self.vars(parent);
        let st = self.tables.def_types[&parent].clone();
        let fs = fields
            .iter()
            .map(|(n, t)| ((*n).to_string(), self.ty(t, &vars, &st)))
            .collect::<Vec<_>>();
        let ts = fs.iter().map(|(_, t)| t.clone()).collect::<Vec<_>>();
        self.tables.fields.insert(d, fs);
        self.tables
            .variants
            .entry(parent)
            .or_default()
            .push((d, ts));
        self.tables.def_types.insert(d, st);
    }
    fn integer_methods(&mut self) {
        let mut templates = self
            .tables
            .primitive_methods
            .iter()
            .filter(|((owner, _), _)| owner == "i53")
            .map(|((_, name), d)| (name.clone(), *d))
            .collect::<Vec<_>>();
        templates.sort_by(|a, b| a.0.cmp(&b.0));
        for kind in [
            IntKind::Size,
            IntKind::U8,
            IntKind::I64,
            IntKind::I8,
            IntKind::I16,
            IntKind::I32,
            IntKind::U16,
            IntKind::U32,
            IntKind::U64,
        ] {
            for (name, template) in &templates {
                let original = self.tables.fn_sigs[template].clone();
                let mut info = self.tables.def(*template).clone();
                info.name = name.clone();
                let d = self.tables.add_def(info);
                let replace = |t: &Ty| replace_integer(t, kind);
                let params = original
                    .params
                    .iter()
                    .map(|(p, mode, ty)| {
                        let mut info = self.tables.def(*p).clone();
                        info.parent = Some(d);
                        let p = self.tables.add_def(info);
                        let ty = replace(ty);
                        self.tables.def_types.insert(p, ty.clone());
                        (p, *mode, ty)
                    })
                    .collect();
                self.tables.fn_sigs.insert(
                    d,
                    FnSig {
                        def: d,
                        params,
                        ret: replace(&original.ret),
                        ..original
                    },
                );
                self.tables.method_receivers.insert(d, Ty::Int(kind));
                self.tables
                    .primitive_methods
                    .insert((kind.name().into(), name.clone()), d);
                self.tables.item_states.insert(d, ItemState::Complete);
            }
        }
    }
    pub fn function(
        &mut self,
        owner: &str,
        name: &str,
        gs: &str,
        mode: Option<ParamMode>,
        params: &[(&str, ParamMode, &str)],
        ret: &str,
        effects: &[Effect],
        intrinsic: &str,
    ) {
        let owner_name = owner.split('<').next().unwrap_or(owner);
        let parent = self.names.get(owner_name).copied().unwrap_or(self.root);
        let mut fn_info = info(DefKind::Fn, name, Some(parent));
        if !intrinsic.is_empty() {
            fn_info.builtin = Some(intrinsic.into());
        }
        fn_info.state = Some(ItemState::Complete);
        let d = self.tables.add_def(fn_info);
        let mut generics = self
            .tables
            .generics
            .get(&parent)
            .cloned()
            .unwrap_or_default();
        if owner == "Handle<Scope>" || owner == "List<u8>" || intrinsic == "instance.spawn" {
            generics.clear();
        }
        generics.extend(self.generics(d, gs));
        let vars = generics
            .iter()
            .map(|d| (self.tables.def(*d).name.clone(), *d))
            .collect();
        let st = if owner.is_empty() {
            Ty::Error
        } else if owner == "Handle<Scope>"
            || owner == "List<u8>"
            || owner == "Frozen<List<T>>"
            || owner.starts_with("[]")
        {
            self.ty(owner, &vars, &Ty::SelfTy)
        } else {
            self.tables
                .def_types
                .get(&parent)
                .cloned()
                .unwrap_or_else(|| primitive(owner).unwrap_or(Ty::SelfTy))
        };
        let ps: Vec<(DefId, ParamMode, Ty)> = params
            .iter()
            .map(|(n, m, t)| {
                let mut info = info(DefKind::Param, n, Some(d));
                info.param_mode = Some(*m);
                info.mutable = *m == ParamMode::Inout;
                let p = self.tables.add_def(info);
                let ty = self.ty(t, &vars, &st);
                self.tables.def_types.insert(p, ty.clone());
                (p, *m, ty)
            })
            .collect();
        if ret.starts_with("[]") && ret.ends_with(" @self") {
            self.tables.view_origins.insert(
                d,
                ViewOrigin {
                    parameter: None,
                    mode: mode.unwrap_or(ParamMode::Default),
                },
            );
        }
        let mut ret = self.ty(ret, &vars, &st);
        if intrinsic == "json.decode_in" {
            fn region(ty: &Ty, param: DefId) -> Ty {
                if let Ty::Region { inner, .. } = ty {
                    Ty::Region {
                        inner: inner.clone(),
                        region: param,
                    }
                } else {
                    crate::infer::map_ty(ty, &mut |t| region(t, param))
                }
            }
            ret = region(&ret, ps[0].0);
        }
        self.tables.fn_sigs.insert(
            d,
            FnSig {
                def: d,
                is_async: false,
                generics: generics.clone(),
                self_mode: mode,
                params: ps,
                ret,
                effects: EffectSet {
                    effects: effects.to_vec(),
                    vars: vec![],
                },
                effects_declared: true,
                uses: vec![],
                uses_declared: true,
            },
        );
        self.tables.generics.insert(d, generics);
        self.tables.item_states.insert(d, ItemState::Complete);
        if !owner.is_empty() {
            self.tables.method_receivers.insert(d, st);
        }
        if primitive(owner).is_some() {
            self.tables
                .primitive_methods
                .insert((owner.into(), name.into()), d);
        }
    }
}
fn split(s: &str) -> Vec<&str> {
    if s.is_empty() {
        return vec![];
    }
    let mut depth = 0;
    let mut start = 0;
    let mut parts = vec![];
    for (i, c) in s.char_indices() {
        match c {
            '<' | '(' => depth += 1,
            '>' if i > 0 && s.as_bytes()[i - 1] == b'-' => {}
            '>' | ')' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(s[start..].trim());
    parts
}
pub(crate) fn primitive(s: &str) -> Option<Ty> {
    Some(match s {
        "bool" => Ty::Bool,
        "string" => Ty::Str,
        "bytes" => Ty::Bytes,
        "()" => Ty::Unit,
        "Never" => Ty::Never,
        "f32" => Ty::Float(FloatKind::F32),
        "f64" => Ty::Float(FloatKind::F64),
        _ => Ty::Int(IntKind::from_name(s)?),
    })
}

fn replace_integer(ty: &Ty, kind: IntKind) -> Ty {
    if matches!(ty, Ty::Int(IntKind::I53)) {
        Ty::Int(kind)
    } else {
        crate::infer::map_ty(ty, &mut |t| replace_integer(t, kind))
    }
}

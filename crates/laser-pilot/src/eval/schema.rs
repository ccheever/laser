//! @ref LLP 0001.000#d3-the-mapping-table — the checked type fixes every wire representation
use super::{
    EvalResult, Evaluator, Flow,
    schema_data::{base64, unbase64},
};
use crate::{
    builtins::json::{self, node},
    fault::Trap,
    place::Place,
    value::*,
};
use laser_sema::{
    DefId, Ty,
    tables::DefKind,
    types::{FloatKind, IntKind},
};
use laser_syntax::ast::{Expr, ExprKind, Form};
use std::collections::{HashMap, HashSet};

type CodecResult = Result<Value, Failure>;

enum Failure {
    Limit,
    Shape { path: String, expected: String },
    Inexact,
    Flow(Flow),
}
impl Failure {
    fn shape(path: &str, expected: &str) -> Self {
        Self::Shape {
            path: path.into(),
            expected: expected.into(),
        }
    }
    fn at(self, location: &str) -> Self {
        match self {
            Self::Shape { path, expected } if path.is_empty() => Self::Shape {
                path: location.into(),
                expected,
            },
            other => other,
        }
    }
    fn value(self) -> Result<Value, Flow> {
        Ok(match self {
            Self::Shape { path, expected } => {
                json::error(2, vec![Value::string(path), Value::string(expected)])
            }
            Self::Inexact => json::error(3, vec![]),
            Self::Limit => json::error(1, vec![Value::string("max_work")]),
            Self::Flow(flow) => return Err(flow),
        })
    }
}
impl From<Trap> for Failure {
    fn from(trap: Trap) -> Self {
        match trap.code {
            "E_OVERFLOW" => Self::Inexact,
            "E_TYPE_MISMATCH" => Self::shape("", &trap.message),
            _ => Self::Flow(trap.into()),
        }
    }
}
impl From<Flow> for Failure {
    fn from(flow: Flow) -> Self {
        match flow {
            Flow::Trap(trap) => trap.into(),
            flow => Self::Flow(flow),
        }
    }
}

impl Evaluator<'_> {
    pub(super) fn enter_call_types(&mut self, expr: &Expr) -> Option<HashMap<DefId, Ty>> {
        if !matches!(
            expr.kind,
            ExprKind::Call { .. } | ExprKind::MethodCall { .. }
        ) {
            return None;
        }
        let node = self.program.node(expr.id);
        let has_bindings = if node.method.is_some() {
            node.generic_call
        } else if let ExprKind::Call { callee, .. } = &expr.kind {
            self.program.node(callee.id).generic_call
        } else {
            false
        };
        if !has_bindings {
            return None;
        }
        let saved = self.type_args.clone();
        let tables = &self.program.tables;
        let mut bindings = HashMap::new();
        if let Some(method) = tables.methods.get(&expr.id) {
            if let Some(sig) = tables.fn_sigs.get(&method.fn_def) {
                bindings.extend(
                    sig.generics
                        .iter()
                        .copied()
                        .zip(method.generic_args.iter().map(|t| substitute(t, &saved))),
                );
            }
        } else if let ExprKind::Call { callee, .. } = &expr.kind {
            let def = tables
                .callables
                .get(&callee.id)
                .and_then(|cs| cs.first())
                .map(|c| c.sig.def)
                .or_else(|| {
                    if let Some(laser_sema::Res::Def(def)) = tables.res(callee.id) {
                        Some(def)
                    } else {
                        None
                    }
                });
            if let Some(def) = def {
                if let (Some(sig), Some(Ty::Fn { params, ret, .. })) =
                    (tables.fn_sigs.get(&def), tables.ty(callee.id))
                {
                    for ((_, _, template), actual) in sig.params.iter().zip(params) {
                        bind_types(template, &substitute(actual, &saved), &mut bindings);
                    }
                    bind_types(&sig.ret, &substitute(ret, &saved), &mut bindings);
                }
            }
        }
        self.type_args.extend(bindings);
        Some(saved)
    }
    pub(super) fn schema_call_type(&self, expr: &Expr) -> Option<Ty> {
        let node = self.program.node(expr.id);
        let is_schema = if node.method.is_some() {
            node.schema_call
        } else if let ExprKind::Call { callee, .. } = &expr.kind {
            self.program.node(callee.id).schema_call
        } else {
            false
        };
        if !is_schema {
            return None;
        }
        let tables = &self.program.tables;
        let method = tables.methods.get(&expr.id);
        let def = method.map(|m| m.fn_def).or_else(|| match &expr.kind {
            ExprKind::Call { callee, .. } => tables
                .callables
                .get(&callee.id)
                .and_then(|cs| cs.first())
                .map(|c| c.sig.def),
            _ => None,
        })?;
        let name = tables.def(def).builtin.as_deref()?;
        if !matches!(
            name,
            "json.encode"
                | "json.to_value"
                | "json.decode"
                | "json.decode_in"
                | "json.from_value"
                | "derive.schema_name"
        ) {
            return None;
        }
        if let Some(ty) = method.and_then(|m| m.generic_args.first()) {
            return Some(substitute(ty, &self.type_args));
        }
        let args = match &expr.kind {
            ExprKind::MethodCall { args, .. } | ExprKind::Call { args, .. } => args,
            _ => return None,
        };
        if matches!(name, "json.encode" | "json.to_value") {
            return tables
                .ty(args.first()?.id)
                .map(|t| substitute(t, &self.type_args));
        }
        match tables.ty(expr.id)? {
            Ty::Adt { args, .. } => args.first().map(|t| substitute(t, &self.type_args)),
            _ => None,
        }
    }

    pub(super) fn schema_name(&self) -> EvalResult {
        fn name(tables: &laser_sema::Tables, ty: &Ty) -> String {
            match ty {
                Ty::Bool => "bool".into(),
                Ty::Int(kind) => kind.name().into(),
                Ty::Float(FloatKind::F32) => "f32".into(),
                Ty::Float(FloatKind::F64) => "f64".into(),
                Ty::Str => "string".into(),
                Ty::Bytes => "bytes".into(),
                Ty::Unit => "()".into(),
                Ty::Adt { def, args } => {
                    let base = &tables.def(*def).name;
                    if args.is_empty() {
                        base.clone()
                    } else {
                        format!(
                            "{base}<{}>",
                            args.iter()
                                .map(|t| name(tables, t))
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    }
                }
                Ty::Tuple(types) => format!(
                    "({})",
                    types
                        .iter()
                        .map(|t| name(tables, t))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                Ty::Array(n, elem) => format!("[{n}]{}", name(tables, elem)),
                _ => format!("{ty:?}"),
            }
        }
        let ty = self
            .schema_types
            .last()
            .ok_or_else(|| Trap::unsupported("checked Schema type missing"))?;
        Ok(Value::string(name(&self.program.tables, ty)))
    }

    pub(super) fn json_intrinsic(&mut self, name: &str, operand: usize) -> EvalResult {
        let ty = self
            .schema_types
            .last()
            .cloned()
            .ok_or_else(|| Trap::unsupported("checked Schema type missing"))?;
        let value = self.intrinsic_arg(operand, 0)?.clone();
        if matches!(name, "json.to_value" | "json.encode") {
            let converted = match self.encode_at(&ty, value, "$", &mut HashSet::new()) {
                Ok(value) => value,
                Err(Failure::Flow(flow)) => return Err(flow),
                // The prelude returns ()/Value, so an encode error has no Result channel.
                Err(Failure::Shape { path, expected }) => {
                    return Err(Trap::type_error(&format!(
                        "JsonError.Shape at {path}: {expected}"
                    ))
                    .into());
                }
                Err(Failure::Inexact) => return Err(Trap::type_error("JsonError.Inexact").into()),
                Err(Failure::Limit) => return Err(Trap::type_error("JsonError.Limit").into()),
            };
            if name == "json.to_value" {
                return Ok(converted);
            }
            let text = json::print(self.cx.world(), &converted)?;
            let Value::Tuple(args) = &mut self.task_mut().operands[operand] else {
                unreachable!()
            };
            let Some(Value::List(out)) = args.get_mut(1) else {
                return Err(Trap::type_error("List<u8> output").into());
            };
            out.extend(text.bytes().map(|b| Value::Int {
                kind: IntKind::U8,
                value: b as i128,
            }));
            return Ok(Value::Unit);
        }
        let mut work = json::Work::new(usize::MAX);
        let value = if name == "json.from_value" {
            value
        } else {
            let offset = usize::from(name == "json.decode_in");
            let buffer = self.intrinsic_arg(operand, offset)?.clone();
            let limits = self.intrinsic_arg(operand, offset + 1)?.clone();
            work = json::Work::new(json::field(self.cx.world(), &limits, "max_work")?.as_index()?);
            let result = json::parse_with_work(self.cx.world_mut(), &buffer, &limits, &mut work)?;
            if result.is_err() {
                return Ok(result);
            }
            let Value::Enum { mut payload, .. } = result else {
                unreachable!()
            };
            payload.remove(0)
        };
        match self.decode_at(&ty, value, "$", &mut work) {
            Ok(v) => {
                if name == "json.decode_in" {
                    let Value::Region(r) = self.intrinsic_arg(operand, 0)? else {
                        return Err(Trap::type_error("Region").into());
                    };
                    let r = *r;
                    let size = v.estimated_bytes();
                    *self
                        .cx
                        .world_mut()
                        .regions
                        .get_mut(&r)
                        .ok_or_else(|| Trap::new("E_REGION_ESCAPE", "region has ended"))? += size;
                }
                Ok(Value::ok(v))
            }
            Err(error) => Ok(Value::err(error.value()?)),
        }
    }

    fn encode_at(
        &mut self,
        ty: &Ty,
        value: Value,
        path: &str,
        active: &mut HashSet<HeapRef>,
    ) -> CodecResult {
        self.encode_inner(ty, value, path, active)
            .map_err(|e| e.at(path))
    }
    fn encode_inner(
        &mut self,
        ty: &Ty,
        value: Value,
        path: &str,
        active: &mut HashSet<HeapRef>,
    ) -> CodecResult {
        if let Value::Frozen(r) | Value::Object(r) = value {
            if !active.insert(r) {
                return Err(Failure::shape(path, "acyclic Schema data"));
            }
            let inner = self.cx.world().read(&Place::root(r))?;
            let result = self.encode_at(ty, inner, path, active);
            active.remove(&r);
            return result;
        }
        Ok(match (ty, value) {
            (Ty::Region { inner, .. }, v) => return self.encode_at(inner, v, path, active),
            (Ty::Unit, Value::Unit) => node(0, vec![]),
            (Ty::Bool, v @ Value::Bool(_)) => node(1, vec![v]),
            (Ty::Str, v @ Value::Str(_)) => node(3, vec![v]),
            (Ty::Bytes, Value::Bytes(b)) => node(3, vec![Value::string(base64(&b))]),
            (Ty::Int(IntKind::I64 | IntKind::U64), Value::Int { value, .. }) => {
                node(3, vec![Value::string(value.to_string())])
            }
            (Ty::Int(_), Value::Int { value, .. }) => {
                let n = json::number(self.cx.world_mut(), value.to_string());
                node(2, vec![n])
            }
            (Ty::Float(kind), Value::Float(v)) => {
                let v = if *kind == FloatKind::F32 {
                    (v as f32) as f64
                } else {
                    v
                };
                if !v.is_finite() {
                    return Err(Failure::shape(path, "finite float"));
                }
                let lexeme = if *kind == FloatKind::F32 {
                    shortest_float(v as f32)
                } else {
                    shortest_float(v)
                };
                let n = json::number(self.cx.world_mut(), lexeme);
                node(2, vec![n])
            }
            (Ty::Tuple(ts), Value::Tuple(xs)) => {
                let mut out = vec![];
                for (i, (t, x)) in ts.iter().zip(xs).enumerate() {
                    out.push(self.encode_at(t, x, &index_path(path, i), active)?);
                }
                node(4, vec![Value::List((out).into())])
            }
            (Ty::Array(_, elem), Value::List(xs)) => {
                return self.encode_list(elem, xs, path, active);
            }
            (Ty::Adt { def, args }, v) => {
                let info = self.program.tables.def(*def);
                let name = if info.span.is_none() {
                    info.name.clone()
                } else {
                    String::new()
                };
                match (name.as_str(), v) {
                    ("Frozen", v) => return self.encode_at(&args[0], v, path, active),
                    ("List" | "Set" | "HashSet", Value::List(xs)) => {
                        return self.encode_list(&args[0], xs, path, active);
                    }
                    ("List" | "Set" | "HashSet", Value::Set(xs) | Value::HashSet(xs)) => {
                        return self.encode_list(&args[0], xs, path, active);
                    }
                    ("Map" | "HashMap", Value::Map(xs) | Value::HashMap(xs)) => {
                        let strings = args[0] == Ty::Str;
                        let mut entries = vec![];
                        for (i, (k, v)) in xs.into_iter().enumerate() {
                            if strings {
                                let p = field_path(path, k.as_str()?);
                                entries.push(Value::Tuple(vec![
                                    k,
                                    self.encode_at(&args[1], v, &p, active)?,
                                ]));
                            } else {
                                let p = index_path(path, i);
                                let k = self.encode_at(&args[0], k, &index_path(&p, 0), active)?;
                                let v = self.encode_at(&args[1], v, &index_path(&p, 1), active)?;
                                entries.push(node(4, vec![Value::List((vec![k, v]).into())]));
                            }
                        }
                        node(
                            if strings { 5 } else { 4 },
                            vec![Value::List((entries).into())],
                        )
                    }
                    (_, Value::Record { fields, .. }) => {
                        if let Some(inner) = self.program.tables.newtype_inners.get(def).cloned() {
                            let ty = self.schema_substitute(*def, args, &inner);
                            return self.encode_at(&ty, fields[0].1.clone(), path, active);
                        }
                        let declared = self
                            .program
                            .tables
                            .fields
                            .get(def)
                            .cloned()
                            .ok_or_else(|| Trap::type_error("checked record fields"))?;
                        let mut entries = vec![];
                        for (name, ty) in declared {
                            let v = fields
                                .iter()
                                .find(|(n, _)| *n == name)
                                .ok_or_else(|| Trap::type_error("required field"))?
                                .1
                                .clone();
                            let ty = self.schema_substitute(*def, args, &ty);
                            let v = if self.program.patches.contains(def) {
                                let Value::Enum {
                                    def: PATCH,
                                    variant,
                                    mut payload,
                                } = v
                                else {
                                    return Err(Trap::type_error("Patch field").into());
                                };
                                if variant == 0 {
                                    continue;
                                }
                                let Ty::Adt {
                                    args: field_args, ..
                                } = &ty
                                else {
                                    return Err(Trap::type_error("Patch type").into());
                                };
                                let inner = field_args
                                    .first()
                                    .ok_or_else(|| Trap::type_error("Patch payload type"))?;
                                let value = payload.remove(0);
                                if let Ty::Adt { def, args } = inner {
                                    if self.program.tables.def(*def).name == "Option" {
                                        let Value::Enum {
                                            variant,
                                            mut payload,
                                            ..
                                        } = value
                                        else {
                                            return Err(Trap::type_error("Option").into());
                                        };
                                        if variant == 0 {
                                            node(0, vec![])
                                        } else {
                                            self.encode_at(
                                                &args[0],
                                                payload.remove(0),
                                                &field_path(path, &name),
                                                active,
                                            )?
                                        }
                                    } else {
                                        self.encode_at(
                                            inner,
                                            value,
                                            &field_path(path, &name),
                                            active,
                                        )?
                                    }
                                } else {
                                    self.encode_at(inner, value, &field_path(path, &name), active)?
                                }
                            } else {
                                self.encode_at(&ty, v, &field_path(path, &name), active)?
                            };
                            entries.push(Value::Tuple(vec![Value::string(name), v]));
                        }
                        node(5, vec![Value::List((entries).into())])
                    }
                    (
                        _,
                        Value::Enum {
                            variant, payload, ..
                        },
                    ) => {
                        let variants = self
                            .program
                            .tables
                            .variants
                            .get(def)
                            .cloned()
                            .ok_or_else(|| Trap::type_error("checked enum variants"))?;
                        let (vd, types) = variants
                            .get(variant)
                            .ok_or_else(|| Trap::type_error("known variant"))?;
                        let tag = self.program.tables.def(*vd).name.clone();
                        let mut entries = vec![Value::Tuple(vec![
                            Value::string("tag"),
                            node(3, vec![Value::string(tag)]),
                        ])];
                        if !types.is_empty() {
                            let mut xs = vec![];
                            for (i, (ty, v)) in types.iter().zip(payload).enumerate() {
                                let ty = self.schema_substitute(*def, args, ty);
                                xs.push(self.encode_at(
                                    &ty,
                                    v,
                                    &index_path(&field_path(path, "payload"), i),
                                    active,
                                )?);
                            }
                            entries.push(Value::Tuple(vec![
                                Value::string("payload"),
                                node(4, vec![Value::List((xs).into())]),
                            ]));
                        }
                        node(5, vec![Value::List((entries).into())])
                    }
                    _ => return Err(Failure::shape(path, "Schema data")),
                }
            }
            _ => return Err(Failure::shape(path, "Schema data")),
        })
    }
    fn encode_list(
        &mut self,
        ty: &Ty,
        xs: impl IntoIterator<Item = Value>,
        path: &str,
        active: &mut HashSet<HeapRef>,
    ) -> CodecResult {
        let mut out = vec![];
        for (i, x) in xs.into_iter().enumerate() {
            out.push(self.encode_at(ty, x, &index_path(path, i), active)?);
        }
        Ok(node(4, vec![Value::List((out).into())]))
    }

    fn decode_at(
        &mut self,
        ty: &Ty,
        value: Value,
        path: &str,
        work: &mut json::Work,
    ) -> CodecResult {
        work.charge(1).map_err(|_| Failure::Limit)?;
        self.decode_inner(ty, value, path, work)
            .map_err(|e| e.at(path))
    }
    fn decode_inner(
        &mut self,
        ty: &Ty,
        value: Value,
        path: &str,
        work: &mut json::Work,
    ) -> CodecResult {
        let value = value.unjson().clone();
        let Value::Enum {
            variant, payload, ..
        } = &value
        else {
            return Err(Failure::shape(path, "JSON Value"));
        };
        match ty {
            Ty::Region { inner, .. } => return self.decode_at(inner, value, path, work),
            Ty::Unit if *variant == 0 => return Ok(Value::Unit),
            Ty::Bool if *variant == 1 => return Ok(payload[0].clone()),
            Ty::Str if *variant == 3 => return Ok(payload[0].clone()),
            Ty::Bytes if *variant == 3 => {
                return Ok(Value::Bytes(unbase64(payload[0].as_str()?)?.into()));
            }
            Ty::Int(kind) => {
                let n = if matches!(kind, IntKind::I64 | IntKind::U64) {
                    let text = string(&value)?;
                    let n = text
                        .parse::<i128>()
                        .map_err(|_| Trap::type_error("canonical decimal integer"))?;
                    if n.to_string() != text {
                        return Err(Failure::shape(path, "canonical decimal integer"));
                    }
                    n
                } else {
                    if *variant != 2 {
                        return Err(Failure::shape(path, "JSON number"));
                    }
                    let text = json::field(self.cx.world(), &payload[0], "lexeme")?;
                    json::exact_integer(text.as_str()?).ok_or(Failure::Inexact)?
                };
                return Ok(crate::numbers::checked(*kind, n)?);
            }
            Ty::Float(kind) if *variant == 2 => {
                let text = json::field(self.cx.world(), &payload[0], "lexeme")?;
                let n = if *kind == FloatKind::F32 {
                    text.as_str()?.parse::<f32>().map(|n| n as f64)
                } else {
                    text.as_str()?.parse::<f64>()
                }
                .map_err(|_| Trap::type_error("float"))?;
                if !n.is_finite() {
                    return Err(Failure::shape(path, "finite float"));
                }
                return Ok(Value::Float(n));
            }
            Ty::Tuple(ts) => {
                let xs = array(&value)?;
                if xs.len() != ts.len() {
                    return Err(Failure::shape(path, "tuple length"));
                }
                let mut out = vec![];
                for (i, (ty, v)) in ts.iter().zip(xs).enumerate() {
                    out.push(self.decode_at(ty, v.clone(), &index_path(path, i), work)?);
                }
                return Ok(Value::Tuple(out));
            }
            Ty::Array(n, elem) => {
                let xs = array(&value)?;
                if xs.len() as u64 != *n {
                    return Err(Failure::shape(path, "fixed array length"));
                }
                return self.decode_list(elem, xs, path, work);
            }
            Ty::Adt { def, args } => return self.decode_adt(*def, args, value, path, work),
            _ => {}
        }
        Err(Failure::shape(path, "Schema shape"))
    }
    fn decode_adt(
        &mut self,
        def: DefId,
        args: &[Ty],
        value: Value,
        path: &str,
        work: &mut json::Work,
    ) -> CodecResult {
        let info = self.program.tables.def(def).clone();
        match if info.span.is_none() {
            info.name.as_str()
        } else {
            ""
        } {
            "Frozen" => {
                let v = self.decode_at(&args[0], value, path, work)?;
                return Ok(self.cx.world_mut().heap.frozen(v));
            }
            "List" => return self.decode_list(&args[0], array(&value)?, path, work),
            "Map" | "HashMap" => {
                let mut entries = vec![];
                if args[0] == Ty::Str {
                    for (k, v) in object(&value, path)? {
                        let v = self.decode_at(&args[1], v, &field_path(path, &k), work)?;
                        entries.push(Value::Tuple(vec![Value::string(k), v]));
                    }
                } else {
                    for (i, entry) in array(&value)?.iter().enumerate() {
                        let pair = array(entry)?;
                        let p = index_path(path, i);
                        if pair.len() != 2 {
                            return Err(Failure::shape(&p, "key/value pair"));
                        }
                        entries.push(Value::Tuple(vec![
                            self.decode_at(&args[0], pair[0].clone(), &index_path(&p, 0), work)?,
                            self.decode_at(&args[1], pair[1].clone(), &index_path(&p, 1), work)?,
                        ]));
                    }
                }
                return self.schema_collection(
                    if info.name == "Map" {
                        "map.from_entries"
                    } else {
                        "hashmap.from_entries"
                    },
                    entries,
                    work,
                );
            }
            "Set" | "HashSet" => {
                let Value::List(xs) = self.decode_list(&args[0], array(&value)?, path, work)?
                else {
                    unreachable!()
                };
                return self.schema_collection(
                    if info.name == "Set" {
                        "set.from_list"
                    } else {
                        "hashset.from_list"
                    },
                    (xs).into_iter().collect(),
                    work,
                );
            }
            _ => {}
        }
        if let Some(inner) = self.program.tables.newtype_inners.get(&def).cloned() {
            let inner = self.schema_substitute(def, args, &inner);
            let v = self.decode_at(&inner, value, path, work)?;
            // @ref LLP 0001.000#d4-refinements-are-validation-rules — ingress runs the constructor guard
            return Ok(self.newtype_call(def, "new", &[v])?);
        }
        if info.kind == DefKind::Record {
            let input = object(&value, path)?;
            let declared = self
                .program
                .tables
                .fields
                .get(&def)
                .cloned()
                .ok_or_else(|| Trap::type_error("checked record fields"))?;
            work.charge(input.len().saturating_mul(declared.len()).saturating_mul(2))
                .map_err(|_| Failure::Limit)?;
            closed(
                &input,
                &declared.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
                path,
            )?;
            let mut fields = vec![];
            for (name, ty) in declared {
                let p = field_path(path, &name);
                let entry = input.iter().find(|(n, _)| *n == name);
                let ty = self.schema_substitute(def, args, &ty);
                // @ref LLP 0001.019#3-data-shaping-two-generated-declaration-forms-and-one-derive — omission and explicit null are distinct patch states
                if self.program.patches.contains(&def) {
                    let value = if let Some((_, v)) = entry {
                        let Ty::Adt { args, .. } = &ty else {
                            return Err(Trap::type_error("Patch type").into());
                        };
                        let inner = args
                            .first()
                            .ok_or_else(|| Trap::type_error("Patch payload type"))?;
                        let value = if let Ty::Adt { def, args } = inner {
                            if self.program.tables.def(*def).name == "Option" {
                                if matches!(
                                    v.unjson(),
                                    Value::Enum {
                                        def: JSON_VALUE,
                                        variant: 0,
                                        ..
                                    }
                                ) {
                                    Value::none()
                                } else {
                                    Value::some(self.decode_at(&args[0], v.clone(), &p, work)?)
                                }
                            } else {
                                self.decode_at(inner, v.clone(), &p, work)?
                            }
                        } else {
                            self.decode_at(inner, v.clone(), &p, work)?
                        };
                        Value::Enum {
                            def: PATCH,
                            variant: 1,
                            payload: vec![value],
                        }
                    } else {
                        Value::Enum {
                            def: PATCH,
                            variant: 0,
                            payload: vec![],
                        }
                    };
                    fields.push((name, value));
                } else {
                    let v = entry
                        .ok_or_else(|| Failure::shape(&p, "required field"))?
                        .1
                        .clone();
                    fields.push((name, self.decode_at(&ty, v, &p, work)?));
                }
            }
            return Ok(match info.form.unwrap_or(Form::Value) {
                Form::Object => self.cx.world_mut().heap.object(def, fields),
                Form::Frozen => self
                    .cx
                    .world_mut()
                    .heap
                    .frozen(Value::Record { def, fields }),
                Form::Value => Value::Record { def, fields },
            });
        }
        let fields = object(&value, path)?;
        closed(&fields, &["tag", "payload"], path)?;
        let tag = string(&required(&fields, "tag", path)?)?;
        let variants = self
            .program
            .tables
            .variants
            .get(&def)
            .cloned()
            .ok_or_else(|| Trap::type_error("checked enum variants"))?;
        work.charge(variants.len()).map_err(|_| Failure::Limit)?;
        let variant = variants
            .iter()
            .position(|(vd, _)| self.program.tables.def(*vd).name == tag)
            .ok_or_else(|| Failure::shape(&field_path(path, "tag"), "known enum tag"))?;
        let types = &variants[variant].1;
        let mut payload = vec![];
        if types.is_empty() {
            if fields.iter().any(|(n, _)| n == "payload") {
                return Err(Failure::shape(
                    &field_path(path, "payload"),
                    "unit variant without payload",
                ));
            }
        } else {
            let p = field_path(path, "payload");
            let input = required(&fields, "payload", path)?;
            let xs = array(&input)?;
            if xs.len() != types.len() {
                return Err(Failure::shape(&p, "enum payload arity"));
            }
            for (i, (ty, v)) in types.iter().zip(xs).enumerate() {
                let ty = self.schema_substitute(def, args, ty);
                payload.push(self.decode_at(&ty, v.clone(), &index_path(&p, i), work)?);
            }
        }
        let def = match if info.span.is_none() {
            info.name.as_str()
        } else {
            ""
        } {
            "Option" => OPTION,
            "Result" => RESULT,
            _ => def,
        };
        Ok(Value::Enum {
            def,
            variant,
            payload,
        })
    }
    fn decode_list(
        &mut self,
        ty: &Ty,
        xs: &[Value],
        path: &str,
        work: &mut json::Work,
    ) -> CodecResult {
        let mut out = vec![];
        for (i, v) in xs.iter().enumerate() {
            out.push(self.decode_at(ty, v.clone(), &index_path(path, i), work)?);
        }
        Ok(Value::List((out).into()))
    }
    fn schema_collection(
        &mut self,
        intrinsic: &str,
        xs: Vec<Value>,
        work: &mut json::Work,
    ) -> CodecResult {
        // Ordered insertion and collision checks can inspect every existing key.
        work.charge(xs.len().saturating_mul(xs.len()))
            .map_err(|_| Failure::Limit)?;
        let mut args = [
            Value::List((xs).into()),
            Value::Enum {
                def: COLLISION_POLICY,
                variant: 0,
                payload: vec![],
            },
        ];
        let task = self.cx.task;
        let built = crate::builtins::invoke(self.cx.world_mut(), task, intrinsic, &mut args)?;
        if built.is_err() {
            return Err(Failure::shape("", "unique collection keys"));
        }
        let Value::Enum { mut payload, .. } = built else {
            unreachable!()
        };
        Ok(payload.remove(0))
    }
    fn schema_substitute(&self, def: DefId, args: &[Ty], ty: &Ty) -> Ty {
        let vars = self
            .program
            .tables
            .generics
            .get(&def)
            .into_iter()
            .flatten()
            .copied()
            .zip(args.iter().cloned())
            .collect();
        substitute(ty, &vars)
    }
}

pub(super) fn substitute(ty: &Ty, vars: &HashMap<DefId, Ty>) -> Ty {
    match ty {
        Ty::Param(id) => vars.get(id).cloned().unwrap_or_else(|| ty.clone()),
        Ty::Adt { def, args } => Ty::adt(*def, args.iter().map(|t| substitute(t, vars)).collect()),
        Ty::Tuple(ts) => Ty::Tuple(ts.iter().map(|t| substitute(t, vars)).collect()),
        Ty::Array(n, t) => Ty::Array(*n, Box::new(substitute(t, vars))),
        Ty::Region { inner, region } => Ty::Region {
            inner: Box::new(substitute(inner, vars)),
            region: *region,
        },
        _ => ty.clone(),
    }
}
fn bind_types(template: &Ty, actual: &Ty, vars: &mut HashMap<DefId, Ty>) {
    match (template, actual) {
        (Ty::Param(id), ty) => {
            vars.insert(*id, ty.clone());
        }
        (Ty::Adt { def: a, args: ts }, Ty::Adt { def: b, args: us }) if a == b => {
            for (t, u) in ts.iter().zip(us) {
                bind_types(t, u, vars);
            }
        }
        (Ty::Tuple(ts), Ty::Tuple(us)) => {
            for (t, u) in ts.iter().zip(us) {
                bind_types(t, u, vars);
            }
        }
        (Ty::Array(_, t), Ty::Array(_, u)) => bind_types(t, u, vars),
        (Ty::Region { inner: t, .. }, Ty::Region { inner: u, .. }) => bind_types(t, u, vars),
        _ => {}
    }
}
fn array(value: &Value) -> Result<&[Value], Trap> {
    if let Value::Enum {
        variant: 4,
        payload,
        ..
    } = value.unjson()
    {
        if let Some(Value::List(xs)) = payload.first() {
            return Ok(xs);
        }
    }
    Err(Trap::type_error("JSON array"))
}
fn string(value: &Value) -> Result<String, Trap> {
    if let Value::Enum {
        variant: 3,
        payload,
        ..
    } = value.unjson()
    {
        return Ok(crate::builtins::arg(payload, 0)?.as_str()?.into());
    }
    Err(Trap::type_error("JSON string"))
}
fn object(value: &Value, path: &str) -> Result<Vec<(String, Value)>, Failure> {
    let Value::Enum {
        variant: 5,
        payload,
        ..
    } = value.unjson()
    else {
        return Err(Failure::shape(path, "JSON object"));
    };
    let Some(Value::List(xs)) = payload.first() else {
        return Err(Failure::shape(path, "JSON members"));
    };
    let mut fields = vec![];
    let mut seen = HashSet::new();
    for x in xs {
        let Value::Tuple(pair) = x else {
            return Err(Failure::shape(path, "JSON entry"));
        };
        let key = crate::builtins::arg(pair, 0)?.as_str()?.to_owned();
        if !seen.insert(key.clone()) {
            return Err(Failure::shape(
                &field_path(path, &key),
                "unique JSON fields",
            ));
        }
        fields.push((key, crate::builtins::arg(pair, 1)?.clone()));
    }
    Ok(fields)
}
fn required(fields: &[(String, Value)], name: &str, path: &str) -> CodecResult {
    fields
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v.clone())
        .ok_or_else(|| Failure::shape(&field_path(path, name), "required field"))
}
fn closed(fields: &[(String, Value)], names: &[&str], path: &str) -> Result<(), Failure> {
    for (name, _) in fields {
        if !names.contains(&name.as_str()) {
            return Err(Failure::shape(&field_path(path, name), "declared member"));
        }
    }
    Ok(())
}
fn field_path(path: &str, key: &str) -> String {
    if !key.is_empty()
        && key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        && !key.as_bytes()[0].is_ascii_digit()
    {
        format!("{path}.{key}")
    } else {
        format!("{path}[{}]", json::quote(key))
    }
}
fn index_path(path: &str, i: usize) -> String {
    format!("{path}[{i}]")
}
fn shortest_float<T: std::fmt::Display + std::fmt::LowerExp>(value: T) -> String {
    let decimal = value.to_string();
    let exponent = format!("{value:e}");
    if exponent.len() < decimal.len() {
        exponent
    } else {
        decimal
    }
}

#[cfg(test)]
#[path = "schema_patch_tests.rs"]
mod patch_tests;

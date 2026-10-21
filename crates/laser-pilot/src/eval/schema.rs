//! @ref LLP 0001.000#d3-the-mapping-table — codecs validate nominal shape and numeric exactness
use super::{EvalResult, Evaluator, Flow, program::type_name};
use crate::{
    builtins::json::{self, node},
    fault::Trap,
    place::Place,
    value::*,
};
use laser_sema::types::IntKind;
use laser_syntax::ast::*;

impl Evaluator<'_> {
    pub(super) fn json_intrinsic(&mut self, name: &str, operand: usize) -> EvalResult {
        let value = self.intrinsic_arg(operand, 0)?.clone();
        if matches!(name, "json.to_value" | "json.encode") {
            let converted = self.schema_encode(value)?;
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
        let ty = self
            .schema_types
            .last()
            .cloned()
            .ok_or_else(|| Trap::type_error("explicit Schema type argument"))?;
        let value = if name == "json.from_value" {
            value
        } else {
            let offset = usize::from(name == "json.decode_in");
            let mut args = vec![
                self.intrinsic_arg(operand, offset)?.clone(),
                self.intrinsic_arg(operand, offset + 1)?.clone(),
            ];
            let task = self.cx.task;
            let result =
                crate::builtins::invoke(self.cx.world_mut(), task, "json.parse", &mut args)?;
            if result.is_err() {
                return Ok(result);
            }
            let Value::Enum { mut payload, .. } = result else {
                unreachable!()
            };
            payload.remove(0)
        };
        let result = self.schema_decode(&ty, value);
        match result {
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
            Err(Flow::Trap(t)) if t.code == "E_TYPE_MISMATCH" || t.code == "E_OVERFLOW" => {
                Ok(Value::err(json::error(
                    if t.code == "E_OVERFLOW" { 3 } else { 2 },
                    if t.code == "E_OVERFLOW" {
                        vec![]
                    } else {
                        vec![Value::string("$"), Value::string(type_name(&ty))]
                    },
                )))
            }
            other => other,
        }
    }
    fn schema_encode(&mut self, value: Value) -> EvalResult {
        Ok(match value {
            Value::Unit => node(0, vec![]),
            Value::Bool(b) => node(1, vec![Value::Bool(b)]),
            Value::Str(s) => node(3, vec![Value::Str(s)]),
            Value::Int {
                kind: IntKind::I64 | IntKind::U64,
                value,
            } => node(3, vec![Value::string(value.to_string())]),
            Value::Int { value, .. } => {
                let n = json::number(self.cx.world_mut(), value.to_string());
                node(2, vec![n])
            }
            Value::Float(v) if v.is_finite() => {
                let n = json::number(self.cx.world_mut(), v.to_string());
                node(2, vec![n])
            }
            Value::Bytes(b) => node(3, vec![Value::string(base64(&b))]),
            Value::Frozen(r) => {
                let value = self.cx.world().read(&Place::root(r))?;
                return self.schema_encode(value);
            }
            Value::List(xs) | Value::Tuple(xs) | Value::Set(xs) | Value::HashSet(xs) => {
                let mut values = vec![];
                for v in xs {
                    values.push(self.schema_encode(v)?);
                }
                node(4, vec![Value::List(values)])
            }
            Value::Record { def, fields } => {
                if self.program.newtypes.values().any(|(id, _)| *id == def) {
                    return self.schema_encode(fields[0].1.clone());
                }
                let mut entries = vec![];
                for (n, v) in fields {
                    entries.push(Value::Tuple(vec![Value::string(n), self.schema_encode(v)?]));
                }
                node(5, vec![Value::List(entries)])
            }
            Value::Enum {
                def,
                variant,
                payload,
            } => {
                let name = self.program.variant_name(def, variant);
                let tag = name.rsplit('.').next().unwrap_or(&name);
                let mut entries = vec![Value::Tuple(vec![
                    Value::string("tag"),
                    node(3, vec![Value::string(tag)]),
                ])];
                if !payload.is_empty() {
                    let mut xs = vec![];
                    for v in payload {
                        xs.push(self.schema_encode(v)?);
                    }
                    entries.push(Value::Tuple(vec![
                        Value::string("payload"),
                        node(4, vec![Value::List(xs)]),
                    ]));
                }
                node(5, vec![Value::List(entries)])
            }
            Value::Map(xs) | Value::HashMap(xs) => {
                // Key representation is fixed by the whole map; a mixed map is invalid unchecked input.
                let strings = xs.iter().all(|(k, _)| matches!(k, Value::Str(_)));
                let mut entries = vec![];
                for (k, v) in xs {
                    if strings {
                        entries.push(Value::Tuple(vec![k, self.schema_encode(v)?]));
                    } else {
                        let k = self.schema_encode(k)?;
                        let v = self.schema_encode(v)?;
                        entries.push(node(4, vec![Value::List(vec![k, v])]));
                    }
                }
                node(if strings { 5 } else { 4 }, vec![Value::List(entries)])
            }
            _ => return Err(Trap::type_error("Schema data").into()),
        })
    }
    fn schema_decode(&mut self, ty: &Type, value: Value) -> EvalResult {
        let value = value.unjson().clone();
        let Value::Enum {
            variant, payload, ..
        } = &value
        else {
            return Err(Trap::type_error("JSON Value").into());
        };
        if let TypeKind::Array { len, elem } = &ty.kind {
            let xs = array(&value)?;
            if xs.len() as u64 != *len {
                return Err(Trap::type_error("fixed array length").into());
            }
            let mut out = vec![];
            for v in xs {
                out.push(self.schema_decode(elem, v.clone())?);
            }
            return Ok(Value::List(out));
        }
        if let TypeKind::Tuple(types) = &ty.kind {
            if types.is_empty() && *variant == 0 {
                return Ok(Value::Unit);
            }
            let xs = array(&value)?;
            if xs.len() != types.len() {
                return Err(Trap::type_error("tuple length").into());
            }
            let mut values = vec![];
            for (t, v) in types.iter().zip(xs) {
                values.push(self.schema_decode(t, v.clone())?);
            }
            return Ok(Value::Tuple(values));
        }
        let (name, generic) = if let TypeKind::Path(p) = &ty.kind {
            (
                type_name(ty),
                p.segments
                    .last()
                    .map(|s| s.args.clone())
                    .unwrap_or_default(),
            )
        } else {
            return Err(Trap::type_error("Schema type").into());
        };
        let name = name.split('<').next().unwrap_or(&name);
        if let Some(kind) = IntKind::from_name(name) {
            let n = if matches!(kind, IntKind::I64 | IntKind::U64) {
                let text = string(&value)?;
                let n = text
                    .parse::<i128>()
                    .map_err(|_| Trap::type_error("canonical decimal integer"))?;
                if n.to_string() != text {
                    return Err(Trap::type_error("canonical decimal integer").into());
                }
                n
            } else {
                if *variant != 2 {
                    return Err(Trap::type_error("JSON number").into());
                }
                let text = json::field(self.cx.world(), &payload[0], "lexeme")?;
                json::exact_integer(text.as_str()?)
                    .ok_or_else(|| Trap::new("E_OVERFLOW", "inexact JSON integer"))?
            };
            return Ok(crate::numbers::checked(kind, n)?);
        }
        match name {
            "bool" if *variant == 1 => return Ok(payload[0].clone()),
            "string" if *variant == 3 => return Ok(payload[0].clone()),
            "bytes" if *variant == 3 => {
                return Ok(Value::Bytes(unbase64(payload[0].as_str()?)?.into()));
            }
            "f64" | "f32" if *variant == 2 => {
                let text = json::field(self.cx.world(), &payload[0], "lexeme")?;
                let n = text
                    .as_str()?
                    .parse::<f64>()
                    .map_err(|_| Trap::type_error("float"))?;
                if !n.is_finite() {
                    return Err(Trap::type_error("finite float").into());
                }
                return Ok(Value::Float(if name == "f32" {
                    (n as f32) as f64
                } else {
                    n
                }));
            }
            "Map" | "HashMap" => {
                let key = generic
                    .first()
                    .ok_or_else(|| Trap::type_error("map key type"))?;
                let val = generic
                    .get(1)
                    .ok_or_else(|| Trap::type_error("map value type"))?;
                let mut entries = vec![];
                if type_name(key) == "string" {
                    for (k, v) in object(&value)? {
                        entries.push(Value::Tuple(vec![
                            Value::string(k),
                            self.schema_decode(val, v)?,
                        ]));
                    }
                } else {
                    for entry in array(&value)? {
                        let pair = array(entry)?;
                        if pair.len() != 2 {
                            return Err(Trap::type_error("key/value pair").into());
                        }
                        entries.push(Value::Tuple(vec![
                            self.schema_decode(key, pair[0].clone())?,
                            self.schema_decode(val, pair[1].clone())?,
                        ]));
                    }
                }
                let mut args = [
                    Value::List(entries),
                    Value::Enum {
                        def: COLLISION_POLICY,
                        variant: 0,
                        payload: vec![],
                    },
                ];
                let task = self.cx.task;
                let built = crate::builtins::invoke(
                    self.cx.world_mut(),
                    task,
                    if name == "Map" {
                        "map.from_entries"
                    } else {
                        "hashmap.from_entries"
                    },
                    &mut args,
                )?;
                if built.is_err() {
                    return Err(Trap::type_error("unique map keys").into());
                }
                let Value::Enum { mut payload, .. } = built else {
                    unreachable!()
                };
                return Ok(payload.remove(0));
            }
            "Set" | "HashSet" => {
                let elem = generic
                    .first()
                    .ok_or_else(|| Trap::type_error("set element type"))?;
                let mut xs = vec![];
                for v in array(&value)? {
                    xs.push(self.schema_decode(elem, v.clone())?);
                }
                let mut args = [
                    Value::List(xs),
                    Value::Enum {
                        def: COLLISION_POLICY,
                        variant: 0,
                        payload: vec![],
                    },
                ];
                let task = self.cx.task;
                let built = crate::builtins::invoke(
                    self.cx.world_mut(),
                    task,
                    if name == "Set" {
                        "set.from_list"
                    } else {
                        "hashset.from_list"
                    },
                    &mut args,
                )?;
                if built.is_err() {
                    return Err(Trap::type_error("unique set entries").into());
                }
                let Value::Enum { mut payload, .. } = built else {
                    unreachable!()
                };
                return Ok(payload.remove(0));
            }
            "List" => {
                let inner = generic
                    .first()
                    .ok_or_else(|| Trap::type_error("List element type"))?;
                let mut xs = vec![];
                for v in array(&value)? {
                    xs.push(self.schema_decode(inner, v.clone())?);
                }
                return Ok(Value::List(xs));
            }
            "Frozen" => {
                let inner = generic
                    .first()
                    .ok_or_else(|| Trap::type_error("Frozen payload type"))?;
                let v = self.schema_decode(inner, value)?;
                return Ok(self.cx.world_mut().heap.frozen(v));
            }
            "Option" | "Result" => {
                let fields = object(&value)?;
                let tag = string(
                    fields
                        .iter()
                        .find(|(n, _)| n == "tag")
                        .map(|(_, v)| v)
                        .ok_or_else(|| Trap::type_error("enum tag"))?,
                )?;
                let (def, variant, index) = match (name, tag.as_str()) {
                    ("Option", "None") => (OPTION, 0, None),
                    ("Option", "Some") => (OPTION, 1, Some(0)),
                    ("Result", "Ok") => (RESULT, 0, Some(0)),
                    ("Result", "Err") => (RESULT, 1, Some(1)),
                    _ => return Err(Trap::type_error("enum tag").into()),
                };
                let mut payload = vec![];
                if let Some(i) = index {
                    let xs = array(
                        fields
                            .iter()
                            .find(|(n, _)| n == "payload")
                            .map(|(_, v)| v)
                            .ok_or_else(|| Trap::type_error("enum payload"))?,
                    )?;
                    if xs.len() != 1 {
                        return Err(Trap::type_error("enum payload arity").into());
                    }
                    payload.push(
                        self.schema_decode(
                            generic
                                .get(i)
                                .ok_or_else(|| Trap::type_error("generic argument"))?,
                            xs[0].clone(),
                        )?,
                    );
                }
                return Ok(Value::Enum {
                    def,
                    variant,
                    payload,
                });
            }
            _ => {}
        }
        if self.program.newtypes.contains_key(name) {
            let underlying = self
                .program
                .newtype_types
                .get(name)
                .cloned()
                .ok_or_else(|| Trap::type_error("newtype underlying type"))?;
            let v = self.schema_decode(&underlying, value)?;
            return self.newtype_call(self.program.newtypes[name].0, "new", &[v]);
        }
        let def = self
            .program
            .names
            .get(name)
            .copied()
            .ok_or_else(|| Trap::type_error("Schema declaration"))?;
        if let Some(info) = self.program.records.get(&def).cloned() {
            if info.resource || info.form == Form::Object {
                return Err(Trap::type_error("Schema value or frozen record").into());
            }
            let input = object(&value)?;
            if input.len() != info.fields.len() {
                return Err(Trap::type_error("closed record fields").into());
            }
            let mut fields = vec![];
            for field in info.fields {
                let v = input
                    .iter()
                    .find(|(n, _)| *n == field.name.name)
                    .map(|(_, v)| v)
                    .ok_or_else(|| Trap::type_error("required field"))?;
                fields.push((field.name.name, self.schema_decode(&field.ty, v.clone())?));
            }
            let v = Value::Record { def, fields };
            return Ok(if info.form == Form::Frozen {
                self.cx.world_mut().heap.frozen(v)
            } else {
                v
            });
        }
        if let Some(en) = self.program.enums.get(&def).cloned() {
            let fields = object(&value)?;
            let tag = string(
                fields
                    .iter()
                    .find(|(n, _)| n == "tag")
                    .map(|(_, v)| v)
                    .ok_or_else(|| Trap::type_error("enum tag"))?,
            )?;
            let variant = en
                .variants
                .iter()
                .position(|v| v.name.name == tag)
                .ok_or_else(|| Trap::type_error("known enum tag"))?;
            let types = match &en.variants[variant].payload {
                VariantPayload::Unit => vec![],
                VariantPayload::Tuple(ts) => ts.clone(),
                VariantPayload::Record(fs) => fs.iter().map(|f| f.ty.clone()).collect(),
            };
            let xs = if types.is_empty() {
                vec![]
            } else {
                array(
                    fields
                        .iter()
                        .find(|(n, _)| n == "payload")
                        .map(|(_, v)| v)
                        .ok_or_else(|| Trap::type_error("enum payload"))?,
                )?
                .to_vec()
            };
            if types.len() != xs.len() {
                return Err(Trap::type_error("enum payload arity").into());
            }
            let mut payload = vec![];
            for (t, v) in types.iter().zip(xs) {
                payload.push(self.schema_decode(t, v)?);
            }
            return Ok(Value::Enum {
                def,
                variant,
                payload,
            });
        }
        Err(Trap::type_error("Schema shape").into())
    }
}
fn array(value: &Value) -> Result<&[Value], Trap> {
    let value = value.unjson();
    if let Value::Enum {
        variant: 4,
        payload,
        ..
    } = value
    {
        if let Some(Value::List(xs)) = payload.first() {
            return Ok(xs);
        }
    }
    Err(Trap::type_error("JSON array"))
}
fn string(value: &Value) -> Result<String, Trap> {
    let value = value.unjson();
    if let Value::Enum {
        variant: 3,
        payload,
        ..
    } = value
    {
        return Ok(crate::builtins::arg(payload, 0)?.as_str()?.into());
    }
    Err(Trap::type_error("JSON string"))
}
fn object(value: &Value) -> Result<Vec<(String, Value)>, Trap> {
    let value = value.unjson();
    let Value::Enum {
        variant: 5,
        payload,
        ..
    } = value
    else {
        return Err(Trap::type_error("JSON object"));
    };
    let Some(Value::List(xs)) = payload.first() else {
        return Err(Trap::type_error("JSON members"));
    };
    let mut fields = vec![];
    for x in xs {
        let Value::Tuple(pair) = x else {
            return Err(Trap::type_error("JSON entry"));
        };
        let key = crate::builtins::arg(pair, 0)?.as_str()?.to_owned();
        if fields.iter().any(|(k, _)| *k == key) {
            return Err(Trap::type_error("unique JSON fields"));
        }
        fields.push((key, crate::builtins::arg(pair, 1)?.clone()));
    }
    Ok(fields)
}
fn base64(bytes: &[u8]) -> String {
    const ALPH: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let bits = ((c[0] as u32) << 16)
            | ((c.get(1).copied().unwrap_or(0) as u32) << 8)
            | c.get(2).copied().unwrap_or(0) as u32;
        for i in 0..4 {
            out.push(if i > c.len() {
                '='
            } else {
                ALPH[((bits >> (18 - 6 * i)) & 63) as usize] as char
            });
        }
    }
    out
}
fn unbase64(s: &str) -> Result<Vec<u8>, Trap> {
    const ALPH: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    if !s.len().is_multiple_of(4) {
        return Err(Trap::type_error("base64"));
    }
    let mut out = vec![];
    for c in s.as_bytes().chunks(4) {
        let mut bits = 0u32;
        let mut count = 0;
        for b in c {
            bits <<= 6;
            if *b != b'=' {
                bits |= ALPH
                    .iter()
                    .position(|a| a == b)
                    .ok_or_else(|| Trap::type_error("base64"))? as u32;
                count += 1;
            }
        }
        if count < 2 {
            return Err(Trap::type_error("base64"));
        }
        for i in 0..count - 1 {
            out.push((bits >> (16 - i * 8)) as u8);
        }
    }
    if base64(&out) != s {
        return Err(Trap::type_error("canonical base64"));
    }
    Ok(out)
}

use super::{EvalResult, Evaluator, program::type_name};
use crate::{fault::Trap, heap::Payload, value::*};
use laser_sema::types::IntKind;
use laser_syntax::ast::{Form, Type, TypeKind, VariantPayload};

impl Evaluator<'_> {
    pub(crate) fn default_named(&mut self, name: &str, depth: usize) -> EvalResult {
        if depth > 128 {
            return Err(
                Trap::unsupported("recursive Default requires an explicit implementation").into(),
            );
        }
        if let Some(kind) = IntKind::from_name(name) {
            return Ok(Value::Int { kind, value: 0 });
        }
        let builtin = match name {
            "bool" => Some(Value::Bool(false)),
            "f32" | "f64" => Some(Value::Float(0.0)),
            "string" => Some(Value::string("")),
            "bytes" => Some(Value::Bytes(Vec::new().into())),
            "List" => Some(Value::List((vec![]).into())),
            "HashMap" => Some(Value::HashMap(vec![])),
            "HashSet" => Some(Value::HashSet(vec![])),
            "Map" => Some(Value::Map(vec![])),
            "Set" => Some(Value::Set(vec![])),
            "Option" => Some(Value::none()),
            "()" => Some(Value::Unit),
            _ => None,
        };
        if let Some(value) = builtin {
            return Ok(value);
        }
        let def = self
            .program
            .names
            .get(name)
            .copied()
            .ok_or_else(|| Trap::new("E_UNRESOLVED_NAME", format!("Default type {name}")))?;
        if let Some(info) = self.program.records.get(&def).cloned() {
            if info.resource {
                return Err(Trap::unsupported("resource Default").into());
            }
            let mut fields = Vec::new();
            for field in info.fields {
                fields.push((field.name.name, self.default_type(&field.ty, depth + 1)?));
            }
            let value = Value::Record { def, fields };
            return Ok(match info.form {
                Form::Value => value,
                Form::Object => {
                    Value::Object(self.cx.world_mut().heap.alloc(Payload::Object(value)))
                }
                Form::Frozen => self.cx.world_mut().heap.frozen(value),
            });
        }
        if let Some(en) = self.program.enums.get(&def).cloned() {
            let variant = en
                .variants
                .first()
                .ok_or_else(|| Trap::unsupported("Default on an empty enum"))?;
            let types = match &variant.payload {
                VariantPayload::Unit => vec![],
                VariantPayload::Tuple(types) => types.clone(),
                VariantPayload::Record(fields) => fields.iter().map(|f| f.ty.clone()).collect(),
            };
            let mut payload = vec![];
            for ty in types {
                payload.push(self.default_type(&ty, depth + 1)?);
            }
            return Ok(Value::Enum {
                def,
                variant: 0,
                payload,
            });
        }
        Err(Trap::unsupported(format!("Default for {name}")).into())
    }
    fn default_type(&mut self, ty: &Type, depth: usize) -> EvalResult {
        match &ty.kind {
            TypeKind::Tuple(types) => {
                let mut values = vec![];
                for ty in types {
                    values.push(self.default_type(ty, depth + 1)?);
                }
                Ok(if values.is_empty() {
                    Value::Unit
                } else {
                    Value::Tuple(values)
                })
            }
            TypeKind::Path(path)
                if path
                    .segments
                    .last()
                    .is_some_and(|s| s.name.name == "Frozen") =>
            {
                let ty = path
                    .segments
                    .last()
                    .and_then(|s| s.args.first())
                    .ok_or_else(|| Trap::type_error("Frozen type argument"))?;
                let value = self.default_type(ty, depth + 1)?;
                Ok(self.cx.world_mut().heap.frozen(value))
            }
            _ => self.default_named(&type_name(ty), depth),
        }
    }
}

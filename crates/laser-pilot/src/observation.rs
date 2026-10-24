//! Typed final results for differential verification, independent of display.
use crate::{
    value::{Value, enum_name},
    world::World,
};
use laser_core::Json;

impl World {
    pub(crate) fn result_snapshot(&self, value: &Value) -> Result<Json, &'static str> {
        self.result_value(value, 0, &mut 1024)
    }
    fn result_value(
        &self,
        value: &Value,
        depth: usize,
        budget: &mut usize,
    ) -> Result<Json, &'static str> {
        if depth >= 16 || *budget == 0 {
            return Err("final result evidence truncated");
        }
        *budget -= 1;
        let mut out = Json::object();
        let (kind, data) = match value.unjson() {
            Value::Unit => ("unit", Json::Null),
            Value::Bool(v) => ("bool", Json::from(*v)),
            Value::Int { kind, value } => {
                out.set("type", format!("{kind:?}").to_lowercase());
                ("int", Json::from(value.to_string()))
            }
            Value::Float(v) => ("f64", Json::from(v.to_bits().to_string())),
            Value::Str(v) if v.len() <= 4096 => ("string", Json::from(v.as_ref())),
            Value::Bytes(v) if v.len() <= 256 => (
                "bytes",
                Json::Array(v.iter().map(|b| Json::from(*b as i64)).collect()),
            ),
            Value::Tuple(xs) => ("tuple", self.result_items(xs, depth, budget)?),
            Value::List(xs) => ("list", self.result_items(xs, depth, budget)?),
            Value::Record { def, fields } => {
                out.set("family", def.0 as usize);
                (
                    "record",
                    Json::Array(
                        fields
                            .iter()
                            .map(|(name, v)| {
                                Ok(Json::Array(vec![
                                    Json::from(name.as_str()),
                                    self.result_value(v, depth + 1, budget)?,
                                ]))
                            })
                            .collect::<Result<_, &'static str>>()?,
                    ),
                )
            }
            Value::Enum {
                def,
                variant,
                payload,
            } => {
                let name = enum_name(*def);
                out.set(
                    "family",
                    if name == "enum" {
                        format!("enum:{}", def.0)
                    } else {
                        name.into()
                    },
                );
                out.set("tag", *variant as usize);
                ("variant", self.result_items(payload, depth, budget)?)
            }
            Value::Range {
                kind,
                lo,
                hi,
                inclusive,
            } => {
                out.set("type", format!("{kind:?}").to_lowercase());
                (
                    "range",
                    Json::Array(vec![
                        lo.to_string().into(),
                        hi.to_string().into(),
                        (*inclusive).into(),
                    ]),
                )
            }
            // Identity-bearing results need their lifetime/ownership model too.
            _ => return Err("final result evidence unsupported or truncated"),
        };
        out.set("kind", kind);
        out.set("value", data);
        Ok(out)
    }
    fn result_items(
        &self,
        values: &[Value],
        depth: usize,
        budget: &mut usize,
    ) -> Result<Json, &'static str> {
        if values.len() > 256 {
            return Err("final result evidence truncated");
        }
        values
            .iter()
            .map(|v| self.result_value(v, depth + 1, budget))
            .collect::<Result<Vec<_>, _>>()
            .map(Json::Array)
    }
}

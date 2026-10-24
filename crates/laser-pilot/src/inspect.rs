use crate::{place::Place, value::Value, world::World};
use laser_core::Json;

impl World {
    pub fn state(&self, path: &str) -> Json {
        let mut parts = path.split('.');
        let first = parts.next().unwrap_or("");
        let Some(mut value) = self.roots.get(first).cloned() else {
            return Json::Null;
        };
        for part in parts {
            if let Value::Object(r) | Value::Frozen(r) | Value::Resource(r) | Value::Handle(r) =
                value
            {
                value = self.heap.read(&Place::root(r)).unwrap_or(Value::Unit);
            }
            value = match value {
                Value::Record { fields, .. } => fields
                    .into_iter()
                    .find(|(k, _)| k == part)
                    .map(|(_, v)| v)
                    .unwrap_or(Value::Unit),
                Value::List(xs) => part
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| xs.get(i).cloned())
                    .unwrap_or(Value::Unit),
                Value::Tuple(xs) => part
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| xs.get(i).cloned())
                    .unwrap_or(Value::Unit),
                _ => Value::Unit,
            };
        }
        self.snapshot(&value, 0)
    }
    // @ref LLP 0001.003#31-the-session-protocol — inspection is bounded and invokes no user code
    pub fn snapshot(&self, value: &Value, depth: usize) -> Json {
        self.snapshot_with_completeness(value, depth).0
    }
    // @ref LLP 0002.001#delivered-cases — completeness is provenance, not a guess from user field names
    pub(crate) fn snapshot_with_completeness(&self, value: &Value, depth: usize) -> (Json, bool) {
        let mut complete = true;
        let json = self.bounded(value, depth, &mut 1024, &mut complete, false);
        (json, complete)
    }
    pub(crate) fn operand_snapshot(&self, value: &Value) -> (Json, bool) {
        let mut complete = true;
        let json = self.bounded(value, 0, &mut 1024, &mut complete, true);
        (json, complete)
    }
    fn bounded(
        &self,
        value: &Value,
        depth: usize,
        budget: &mut usize,
        complete: &mut bool,
        exact: bool,
    ) -> Json {
        if depth >= 16 || *budget == 0 {
            *complete = false;
            return truncated();
        }
        *budget -= 1;
        match value.unjson() {
            Value::Float(v) if exact => Json::from(v.to_bits().to_string()),
            Value::Object(r) | Value::Frozen(r) => {
                let mut j = Json::object();
                j.set("id", r.index as i64);
                j.set("generation", r.generation as i64);
                if let Ok(v) = self.heap.read(&Place::root(*r)) {
                    j.set(
                        "fields",
                        self.bounded(&v, depth + 1, budget, complete, exact),
                    );
                } else {
                    *complete = false;
                }
                j
            }
            Value::Resource(r) | Value::Handle(r) | Value::Task(r) => {
                let mut j = Json::object();
                j.set("id", r.index as i64);
                j.set("open", self.is_open(*r));
                j
            }
            Value::List(xs) => {
                let take = xs.len().min(256).min(*budget);
                let array = Json::Array(
                    xs.iter()
                        .take(take)
                        .map(|v| self.bounded(v, depth + 1, budget, complete, exact))
                        .collect(),
                );
                if take < xs.len() {
                    *complete = false;
                    let mut j = truncated();
                    j.set("items", array);
                    j.set("total", xs.len() as i64);
                    j
                } else {
                    array
                }
            }
            Value::Tuple(xs) | Value::Set(xs) | Value::HashSet(xs) => {
                let take = xs.len().min(256).min(*budget);
                let array = Json::Array(
                    xs.iter()
                        .take(take)
                        .map(|v| self.bounded(v, depth + 1, budget, complete, exact))
                        .collect(),
                );
                if take < xs.len() {
                    *complete = false;
                    let mut j = truncated();
                    j.set("items", array);
                    j.set("total", xs.len() as i64);
                    j
                } else {
                    array
                }
            }
            Value::Record { fields, .. } => {
                let take = fields.len().min(256).min(*budget);
                let object = Json::Object(
                    fields
                        .iter()
                        .take(take)
                        .map(|(k, v)| {
                            (
                                k.clone(),
                                self.bounded(v, depth + 1, budget, complete, exact),
                            )
                        })
                        .collect(),
                );
                if take < fields.len() {
                    *complete = false;
                    let mut j = truncated();
                    j.set("fields", object);
                    j
                } else {
                    object
                }
            }
            Value::Map(xs) | Value::HashMap(xs) => {
                let take = xs.len().min(256).min(*budget / 2);
                let entries = Json::Array(
                    xs.iter()
                        .take(take)
                        .map(|(k, v)| {
                            Json::Array(vec![
                                self.bounded(k, depth + 1, budget, complete, exact),
                                self.bounded(v, depth + 1, budget, complete, exact),
                            ])
                        })
                        .collect(),
                );
                if take < xs.len() {
                    *complete = false;
                    let mut j = truncated();
                    j.set("entries", entries);
                    j.set("total", xs.len() as i64);
                    j
                } else {
                    entries
                }
            }
            Value::Enum {
                def,
                variant,
                payload,
            } => {
                let mut j = Json::object();
                j.set("type", crate::value::enum_name(*def));
                j.set("variant", *variant as i64);
                j.set(
                    "payload",
                    self.bounded(
                        &Value::Tuple(payload.clone()),
                        depth + 1,
                        budget,
                        complete,
                        exact,
                    ),
                );
                j
            }
            Value::Str(s) if s.len() > 4096 => {
                let mut end = 4096;
                while !s.is_char_boundary(end) {
                    end -= 1;
                }
                *complete = false;
                let mut j = truncated();
                j.set("text", &s[..end]);
                j.set("bytes", s.len() as i64);
                j
            }
            Value::Bytes(b) if b.len() > 256 => {
                *complete = false;
                let mut j = truncated();
                j.set(
                    "bytes",
                    Json::Array(b.iter().take(256).map(|v| Json::from(*v as i64)).collect()),
                );
                j.set("length", b.len() as i64);
                j
            }
            _ => value.plain_json(),
        }
    }
}
fn truncated() -> Json {
    let mut j = Json::object();
    j.set("truncated", true);
    j
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn truncation_provenance_cannot_collide_with_user_record_fields() {
        let world = World::default();
        let value = Value::Record {
            def: laser_sema::DefId(0),
            fields: vec![("truncated".into(), Value::Bool(true))],
        };
        let (full, complete) = world.snapshot_with_completeness(&value, 0);
        assert!(complete);
        let (partial, complete) = world.snapshot_with_completeness(&value, 16);
        assert_eq!(full, partial);
        assert!(!complete);
        let (_, complete) =
            world.snapshot_with_completeness(&Value::List((0..300).map(Value::int).collect()), 0);
        assert!(!complete);
    }
    #[test]
    fn inspection_limits_are_explicit_and_do_not_create_roots() {
        let mut world = World::default();
        world
            .roots
            .insert("xs".into(), Value::List((0..300).map(Value::int).collect()));
        let before = world.census();
        let state = world.state("xs");
        assert_eq!(state.get("truncated").and_then(Json::as_bool), Some(true));
        assert_eq!(state.get("total").and_then(Json::as_i64), Some(300));
        assert_eq!(world.census(), before);
        assert_eq!(world.state("xs.1"), Json::from(1i64));
    }
}

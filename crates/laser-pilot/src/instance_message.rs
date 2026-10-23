//! @ref LLP 0001.019#5-failure-isolation-a-child-instance-as-a-library-construct — no heap reference crosses the broker
use crate::{
    fault::{RuntimeResult, Trap},
    heap::Heap,
    place::Place,
    value::*,
};
use laser_sema::DefId;

#[derive(Clone)]
pub(crate) enum Message {
    Scalar(Value),
    JsonSource(Box<Message>, String, usize, usize),
    Frozen(Box<Message>),
    Sequence(u8, Vec<Message>),
    Record(DefId, Vec<(String, Message)>),
    Enum(DefId, usize, Vec<Message>),
    Map(bool, Vec<(Message, Message)>),
}
impl Message {
    pub(crate) fn copy(heap: &Heap, value: &Value) -> RuntimeResult<Self> {
        Self::copy_at(heap, value, 0)
    }
    fn copy_at(heap: &Heap, value: &Value, depth: usize) -> RuntimeResult<Self> {
        if depth > 512 {
            return Err(Trap::new(
                "E_OBJECT_ACROSS_INSTANCE",
                "instance message nesting exceeds 512",
            ));
        }
        let next = |v: &Value| Self::copy_at(heap, v, depth + 1);
        Ok(match value {
            Value::JsonSource {
                value,
                source,
                start,
                end,
            } => Self::JsonSource(Box::new(next(value)?), source.to_string(), *start, *end),
            Value::Frozen(r) => Self::Frozen(Box::new(next(&heap.read(&Place::root(*r))?)?)),
            Value::Record { def, fields } => Self::Record(
                *def,
                fields
                    .iter()
                    .map(|(n, v)| Ok((n.clone(), next(v)?)))
                    .collect::<RuntimeResult<_>>()?,
            ),
            Value::Enum {
                def,
                variant,
                payload,
            } => Self::Enum(
                *def,
                *variant,
                payload.iter().map(next).collect::<RuntimeResult<_>>()?,
            ),
            Value::List(xs) => {
                let kind = match value {
                    Value::Tuple(_) => 0,
                    Value::List(_) => 1,
                    Value::Set(_) => 2,
                    _ => 3,
                };
                Self::Sequence(kind, xs.iter().map(next).collect::<RuntimeResult<_>>()?)
            }
            Value::Tuple(xs) | Value::Set(xs) | Value::HashSet(xs) => {
                let kind = match value {
                    Value::Tuple(_) => 0,
                    Value::List(_) => 1,
                    Value::Set(_) => 2,
                    _ => 3,
                };
                Self::Sequence(kind, xs.iter().map(next).collect::<RuntimeResult<_>>()?)
            }
            Value::Map(xs) | Value::HashMap(xs) => Self::Map(
                matches!(value, Value::HashMap(_)),
                xs.iter()
                    .map(|(k, v)| Ok((next(k)?, next(v)?)))
                    .collect::<RuntimeResult<_>>()?,
            ),
            Value::Str(s) => Self::Scalar(Value::string(s.to_string())),
            Value::Bytes(b) => Self::Scalar(Value::Bytes(b.to_vec().into())),
            Value::Slice {
                backing,
                start,
                len,
            } => Self::Scalar(Value::Slice {
                backing: backing.to_vec().into(),
                start: *start,
                len: *len,
            }),
            Value::Unit
            | Value::Bool(_)
            | Value::Int { .. }
            | Value::Float(_)
            | Value::Range { .. } => Self::Scalar(value.clone()),
            _ => {
                return Err(Trap::new(
                    "E_OBJECT_ACROSS_INSTANCE",
                    "instance messages must contain only handle-free frozen data",
                ));
            }
        })
    }
    pub(crate) fn load(self, heap: &mut Heap) -> Value {
        match self {
            Self::Scalar(v) => v,
            Self::JsonSource(value, source, start, end) => Value::JsonSource {
                value: Box::new(value.load(heap)),
                source: source.into(),
                start,
                end,
            },
            Self::Frozen(v) => {
                let v = v.load(heap);
                heap.frozen(v)
            }
            Self::Record(def, fields) => Value::Record {
                def,
                fields: fields.into_iter().map(|(n, v)| (n, v.load(heap))).collect(),
            },
            Self::Enum(def, variant, payload) => Value::Enum {
                def,
                variant,
                payload: payload.into_iter().map(|v| v.load(heap)).collect(),
            },
            Self::Sequence(kind, xs) => {
                let xs = xs.into_iter().map(|v| v.load(heap)).collect();
                match kind {
                    0 => Value::Tuple(xs),
                    1 => Value::List((xs).into()),
                    2 => Value::Set(xs),
                    _ => Value::HashSet(xs),
                }
            }
            Self::Map(hashed, xs) => {
                let xs = xs
                    .into_iter()
                    .map(|(k, v)| (k.load(heap), v.load(heap)))
                    .collect();
                if hashed {
                    Value::HashMap(xs)
                } else {
                    Value::Map(xs)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::place::Place;
    use std::sync::Arc;

    #[test]
    fn copied_frozen_payloads_rebuild_references_and_backing_in_destination_heap() {
        let mut source = Heap::default();
        let original_bytes: Arc<[u8]> = vec![1, 2, 3].into();
        let frozen = source.frozen(Value::List(
            (vec![Value::Bytes(original_bytes.clone())]).into(),
        ));
        let wire = Message::copy(&source, &frozen).unwrap();
        let mut destination = Heap::default();
        destination.cell(Value::int(99));
        let copied = wire.load(&mut destination);
        assert_ne!(copied.reference(), frozen.reference());
        let Value::List(values) = destination
            .read(&Place::root(copied.reference().unwrap()))
            .unwrap()
        else {
            panic!("list");
        };
        let Value::Bytes(bytes) = &values[0] else {
            panic!("bytes");
        };
        assert_eq!(bytes.as_ref(), original_bytes.as_ref());
        assert!(!Arc::ptr_eq(bytes, &original_bytes));
    }
    #[test]
    fn nested_objects_views_resources_functions_and_caps_cannot_cross() {
        let mut heap = Heap::default();
        let object = heap.object(DefId(0), vec![]);
        let place = heap.cell(Value::List((vec![Value::int(1)]).into()));
        for value in [
            object,
            Value::View {
                place: Box::new(place.clone()),
                start: 0,
                len: 1,
            },
            Value::Resource(place.root),
            Value::Function {
                name: "f".into(),
                def: Some(DefId(0)),
            },
            Value::Cap(CapRef {
                set: 0,
                kind: CapKind::Fs,
            }),
        ] {
            let payload = heap.frozen(Value::Record {
                def: DefId(1),
                fields: vec![("nested".into(), Value::some(value))],
            });
            let error = Message::copy(&heap, &payload)
                .err()
                .expect("boundary rejection");
            assert_eq!(error.code, "E_OBJECT_ACROSS_INSTANCE");
        }
    }
}

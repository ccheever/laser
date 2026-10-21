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
            Value::Tuple(xs) | Value::List(xs) | Value::Set(xs) | Value::HashSet(xs) => {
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
                    1 => Value::List(xs),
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

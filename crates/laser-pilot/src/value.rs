use std::{cmp::Ordering, sync::Arc};

use laser_core::Json;
use laser_sema::{DefId, types::IntKind};

use crate::fault::{RuntimeResult, Trap};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HeapRef {
    pub index: usize,
    pub generation: u64,
}

pub type ObjRef = HeapRef;
pub type FrozenRef = HeapRef;
pub type ResRef = HeapRef;
pub type ClosureRef = HeapRef;
pub type FutureRef = HeapRef;
pub type RegionId = u64;
pub type TaskId = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CapKind {
    Clock,
    Random,
    Env,
    Args,
    Fs,
    Net,
    Console,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CapRef {
    pub set: usize,
    pub kind: CapKind,
}

pub const OPTION: DefId = DefId(u32::MAX);
pub const RESULT: DefId = DefId(u32::MAX - 1);
pub const CLOSED: DefId = DefId(u32::MAX - 2);
pub const CANCELLED: DefId = DefId(u32::MAX - 3);
pub const NET_ERROR: DefId = DefId(u32::MAX - 4);
pub const ORDERING: DefId = DefId(u32::MAX - 5);
pub const UTF8_ERROR: DefId = DefId(u32::MAX - 6);
pub const CAPS: DefId = DefId(u32::MAX - 7);
pub const RESPONSE: DefId = DefId(u32::MAX - 8);
pub const BOX: DefId = DefId(u32::MAX - 9);
pub const REQUEST: DefId = DefId(u32::MAX - 12);

pub const COLLISION_ERROR: DefId = DefId(u32::MAX - 20);
pub const PATCH: DefId = DefId(u32::MAX - 21);
pub const COLLISION_POLICY: DefId = DefId(u32::MAX - 22);
pub const OP_ERROR: DefId = DefId(u32::MAX - 23);
pub const RESOLUTION: DefId = DefId(u32::MAX - 24);
pub const STATUS_QUERY: DefId = DefId(u32::MAX - 25);
pub const UNCERTAINTY: DefId = DefId(u32::MAX - 26);
pub const UNRESOLVED: DefId = DefId(u32::MAX - 27);
pub const RESOLVER: DefId = DefId(u32::MAX - 28);
pub const TIMER: DefId = DefId(u32::MAX - 29);
pub const RECEIPT: DefId = DefId(u32::MAX - 30);
pub const RECOVERY_ID: DefId = DefId(u32::MAX - 31);
pub const METADATA: DefId = DefId(u32::MAX - 32);
pub const FS_ERROR: DefId = DefId(u32::MAX - 33);
pub const JSON_VALUE: DefId = DefId(u32::MAX - 34);
pub const JSON_ERROR: DefId = DefId(u32::MAX - 35);
pub const NUMBER: DefId = DefId(u32::MAX - 36);
pub const LIMITS: DefId = DefId(u32::MAX - 37);
pub const SLICE: DefId = DefId(u32::MAX - 38);
pub const CURSOR: DefId = DefId(u32::MAX - 39);
pub const INSTANCE: DefId = DefId(u32::MAX - 40);
pub const FAULT: DefId = DefId(u32::MAX - 41);

#[derive(Clone, Debug)]
pub enum Value {
    Moved,
    JsonSource {
        value: Box<Value>,
        source: Arc<str>,
        start: usize,
        end: usize,
    },
    Unit,
    Bool(bool),
    Int {
        kind: IntKind,
        value: i128,
    },
    Float(f64),
    Str(Arc<str>),
    Bytes(Arc<[u8]>),
    Slice {
        backing: Arc<[u8]>,
        start: usize,
        len: usize,
    },
    View {
        place: Box<crate::place::Place>,
        start: usize,
        len: usize,
    },
    Tuple(Vec<Value>),
    Record {
        def: DefId,
        fields: Vec<(String, Value)>,
    },
    Enum {
        def: DefId,
        variant: usize,
        payload: Vec<Value>,
    },
    List(crate::list::List),
    Map(Vec<(Value, Value)>),
    HashMap(Vec<(Value, Value)>),
    Set(Vec<Value>),
    HashSet(Vec<Value>),
    Range {
        lo: i128,
        hi: i128,
        inclusive: bool,
        kind: IntKind,
    },
    Object(ObjRef),
    Frozen(FrozenRef),
    Resource(ResRef),
    Handle(ResRef),
    Closure(ClosureRef),
    Future(FutureRef),
    Task(ResRef),
    Region(RegionId),
    Cap(CapRef),
    HttpClient {
        cap: CapRef,
        origin: String,
    },
    Dir {
        host: Option<std::sync::Arc<crate::builtins::host_read::Dir>>,
        cap: CapRef,
        path: String,
        write: bool,
    },
    Function {
        name: String,
        def: Option<DefId>,
    },
}

impl Value {
    pub(crate) fn unjson(&self) -> &Self {
        if let Self::JsonSource { value, .. } = self {
            value.unjson()
        } else {
            self
        }
    }

    pub fn int(value: i128) -> Self {
        Self::Int {
            kind: IntKind::I53,
            value,
        }
    }
    pub fn size(value: usize) -> Self {
        Self::Int {
            kind: IntKind::Size,
            value: value as i128,
        }
    }
    pub fn string(value: impl Into<Arc<str>>) -> Self {
        Self::Str(value.into())
    }
    pub fn none() -> Self {
        Self::Enum {
            def: OPTION,
            variant: 0,
            payload: vec![],
        }
    }
    pub fn some(value: Self) -> Self {
        Self::Enum {
            def: OPTION,
            variant: 1,
            payload: vec![value],
        }
    }
    pub fn ok(value: Self) -> Self {
        Self::Enum {
            def: RESULT,
            variant: 0,
            payload: vec![value],
        }
    }
    pub fn err(value: Self) -> Self {
        Self::Enum {
            def: RESULT,
            variant: 1,
            payload: vec![value],
        }
    }
    pub fn closed() -> Self {
        Self::err(Self::Enum {
            def: CLOSED,
            variant: 0,
            payload: vec![],
        })
    }
    pub fn cancelled(net: bool) -> Self {
        Self::err(Self::Enum {
            def: if net { NET_ERROR } else { CANCELLED },
            variant: if net { 2 } else { 0 },
            payload: vec![],
        })
    }
    pub fn ordering(order: Ordering) -> Self {
        Self::Enum {
            def: ORDERING,
            variant: match order {
                Ordering::Less => 0,
                Ordering::Equal => 1,
                Ordering::Greater => 2,
            },
            payload: vec![],
        }
    }
    pub fn is_err(&self) -> bool {
        matches!(
            self,
            Self::Enum {
                def: RESULT,
                variant: 1,
                ..
            }
        )
    }
    pub fn as_int(&self) -> RuntimeResult<i128> {
        if let Self::Int { value, .. } = self {
            Ok(*value)
        } else {
            Err(Trap::type_error("integer"))
        }
    }
    pub fn as_index(&self) -> RuntimeResult<usize> {
        usize::try_from(self.as_int()?)
            .map_err(|_| Trap::new("E_INDEX_OUT_OF_RANGE", "negative or oversized index"))
    }
    pub fn as_bool(&self) -> RuntimeResult<bool> {
        if let Self::Bool(v) = self {
            Ok(*v)
        } else {
            Err(Trap::type_error("bool"))
        }
    }
    pub fn as_str(&self) -> RuntimeResult<&str> {
        if let Self::Str(v) = self {
            Ok(v)
        } else {
            Err(Trap::type_error("string"))
        }
    }
    pub fn as_bytes(&self) -> RuntimeResult<&[u8]> {
        if let Self::Bytes(v) = self {
            Ok(v)
        } else {
            Err(Trap::type_error("bytes"))
        }
    }
    pub fn reference(&self) -> Option<HeapRef> {
        match self {
            Self::Object(r)
            | Self::Frozen(r)
            | Self::Resource(r)
            | Self::Handle(r)
            | Self::Closure(r)
            | Self::Future(r)
            | Self::Task(r) => Some(*r),
            _ => None,
        }
    }
    /// Fallback for runtime-created arguments without a checked expression type.
    /// Checked reads use sema's predicate: an enum's inactive variants matter too.
    pub fn copyable(&self) -> bool {
        match self {
            Self::JsonSource { value, .. } => value.copyable(),
            Self::Slice { .. } | Self::View { .. } => true,
            Self::Unit
            | Self::Bool(_)
            | Self::Int { .. }
            | Self::Float(_)
            | Self::Str(_)
            | Self::Bytes(_)
            | Self::Object(_)
            | Self::Frozen(_)
            | Self::Handle(_)
            | Self::Region(_)
            | Self::HttpClient { .. }
            | Self::Dir { .. }
            | Self::Cap(_)
            | Self::Function { .. }
            | Self::Closure(_)
            | Self::Range { .. } => true,
            Self::Tuple(xs) | Self::Enum { payload: xs, .. } => xs.iter().all(Self::copyable),
            Self::Record { fields, .. } => fields.iter().all(|(_, v)| v.copyable()),
            _ => false,
        }
    }
    pub fn references(&self, out: &mut Vec<HeapRef>) {
        if let Self::JsonSource { value, .. } = self {
            value.references(out);
            return;
        }
        if let Some(r) = self.reference() {
            out.push(r);
        }
        match self {
            Self::View { place, .. } => place.references(out),
            Self::Tuple(xs)
            | Self::Set(xs)
            | Self::HashSet(xs)
            | Self::Enum { payload: xs, .. } => xs.iter().for_each(|x| x.references(out)),
            Self::List(xs) => xs.iter().for_each(|x| x.references(out)),
            Self::Record { fields, .. } => fields.iter().for_each(|(_, v)| v.references(out)),
            Self::Map(xs) | Self::HashMap(xs) => xs.iter().for_each(|(k, v)| {
                k.references(out);
                v.references(out);
            }),
            _ => {}
        }
    }
    pub fn estimated_bytes(&self) -> usize {
        match self {
            Self::JsonSource { value, .. } => value.estimated_bytes(),
            Self::Str(s) => s.len(),
            Self::Bytes(b) => b.len(),
            Self::Tuple(xs)
            | Self::Set(xs)
            | Self::HashSet(xs)
            | Self::Enum { payload: xs, .. } => xs.iter().map(Self::estimated_bytes).sum(),
            Self::List(xs) => xs.iter().map(Self::estimated_bytes).sum(),
            Self::Record { fields, .. } => fields.iter().map(|(_, v)| v.estimated_bytes()).sum(),
            Self::Map(xs) | Self::HashMap(xs) => xs
                .iter()
                .map(|(k, v)| k.estimated_bytes() + v.estimated_bytes())
                .sum(),
            _ => 16,
        }
    }
    pub fn plain_json(&self) -> Json {
        match self {
            Self::JsonSource { value, .. } => value.plain_json(),
            Self::Unit => Json::Null,
            Self::Bool(v) => (*v).into(),
            Self::Int { value, .. } if value.abs() <= (1 << 53) - 1 => Json::Number(*value as f64),
            Self::Int { value, .. } => value.to_string().into(),
            Self::Float(v) if v.is_finite() => Json::Number(*v),
            Self::Float(v) => v.to_string().into(),
            Self::Str(v) => v.to_string().into(),
            Self::Bytes(v) => Json::Array(v.iter().map(|b| Json::from(*b as i64)).collect()),
            Self::List(xs) => Json::Array(xs.iter().map(Self::plain_json).collect()),
            Self::Tuple(xs) | Self::Set(xs) | Self::HashSet(xs) => {
                Json::Array(xs.iter().map(Self::plain_json).collect())
            }
            Self::Record { fields, .. } => Json::Object(
                fields
                    .iter()
                    .map(|(k, v)| (k.clone(), v.plain_json()))
                    .collect(),
            ),
            Self::Enum {
                def,
                variant,
                payload,
            } => {
                let mut j = Json::object();
                j.set("type", enum_name(*def));
                j.set("variant", *variant as i64);
                j.set(
                    "payload",
                    Json::Array(payload.iter().map(Self::plain_json).collect()),
                );
                j
            }
            Self::Map(xs) | Self::HashMap(xs) => Json::Array(
                xs.iter()
                    .map(|(k, v)| Json::Array(vec![k.plain_json(), v.plain_json()]))
                    .collect(),
            ),
            _ => self.display().into(),
        }
    }
    pub fn display(&self) -> String {
        match self {
            Self::JsonSource { value, .. } => value.display(),
            Self::Moved => "<moved>".into(),
            Self::Slice {
                backing,
                start,
                len,
            } => format!("{:?}", &backing[*start..*start + *len]),
            Self::View { place, start, len } => {
                format!("view#{}[{start}..{}]", place.root.index, start + len)
            }
            Self::Unit => "()".into(),
            Self::Bool(v) => v.to_string(),
            Self::Int { value, .. } => value.to_string(),
            Self::Float(v) => v.to_string(),
            Self::Str(s) => s.to_string(),
            Self::Bytes(b) => format!("{b:?}"),
            Self::List(xs) => format!(
                "[{}]",
                xs.iter().map(Self::display).collect::<Vec<_>>().join(", ")
            ),
            Self::Tuple(xs) | Self::Set(xs) | Self::HashSet(xs) => format!(
                "[{}]",
                xs.iter().map(Self::display).collect::<Vec<_>>().join(", ")
            ),
            Self::Record { fields, .. } => format!(
                "{{ {} }}",
                fields
                    .iter()
                    .map(|(k, v)| format!("{k}: {}", v.display()))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Enum {
                def,
                variant,
                payload,
            } => format!(
                "{}.{}({})",
                enum_name(*def),
                variant,
                payload
                    .iter()
                    .map(Self::display)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Map(xs) | Self::HashMap(xs) => format!(
                "{{{}}}",
                xs.iter()
                    .map(|(k, v)| format!("{}: {}", k.display(), v.display()))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Object(r) => format!("object#{}@{}", r.index, r.generation),
            Self::Frozen(r) => format!("frozen#{}@{}", r.index, r.generation),
            Self::Resource(r) | Self::Handle(r) | Self::Task(r) => {
                format!("resource#{}@{}", r.index, r.generation)
            }
            Self::Closure(r) => format!("closure#{}@{}", r.index, r.generation),
            Self::Future(r) => format!("future#{}@{}", r.index, r.generation),
            Self::Region(r) => format!("region#{r}"),
            Self::HttpClient { cap, origin } => format!("http#{}:{origin}", cap.set),
            Self::Dir {
                cap, path, write, ..
            } => {
                format!("dir#{}:{path}:{}", cap.set, if *write { "rw" } else { "r" })
            }
            Self::Cap(r) => format!("{:?}#{}", r.kind, r.set),
            Self::Function { name, .. } => name.clone(),
            Self::Range {
                lo, hi, inclusive, ..
            } => format!("{lo}..{}{hi}", if *inclusive { "=" } else { "" }),
        }
    }
}

pub fn enum_name(def: DefId) -> &'static str {
    match def {
        OPTION => "Option",
        RESULT => "Result",
        CLOSED => "Closed",
        CANCELLED => "Cancelled",
        NET_ERROR => "NetError",
        ORDERING => "Ordering",
        UTF8_ERROR => "Utf8Error",
        PATCH => "Patch",
        COLLISION_POLICY => "CollisionPolicy",
        COLLISION_ERROR => "CollisionError",
        OP_ERROR => "OpError",
        RESOLUTION => "Resolution",
        STATUS_QUERY => "StatusQuery",
        UNCERTAINTY => "Uncertainty",
        FS_ERROR => "FsError",
        JSON_VALUE => "Value",
        JSON_ERROR => "JsonError",
        FAULT => "Fault",
        _ => "enum",
    }
}

// Frozen equality needs the arena. All language comparisons go through Heap::equal.
impl PartialEq for Value {
    fn eq(&self, rhs: &Self) -> bool {
        match (self.unjson(), rhs.unjson()) {
            (Self::Float(a), Self::Float(b)) => a == b,
            _ => self.partial_cmp(rhs) == Some(Ordering::Equal),
        }
    }
}

impl PartialOrd for Value {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        match (self.unjson(), rhs.unjson()) {
            (Self::Unit, Self::Unit) => Some(Ordering::Equal),
            (Self::Bool(a), Self::Bool(b)) => Some(a.cmp(b)),
            (Self::Int { kind: a, value: x }, Self::Int { kind: b, value: y }) if a == b => {
                Some(x.cmp(y))
            }
            (Self::Float(a), Self::Float(b)) => a.partial_cmp(b),
            (Self::List(a), Self::List(b)) => a.partial_cmp(b),
            (Self::Str(a), Self::Str(b)) => Some(a.cmp(b)),
            (Self::Bytes(a), Self::Bytes(b)) => Some(a.cmp(b)),
            (Self::Tuple(a), Self::Tuple(b))
            | (Self::HashSet(a), Self::HashSet(b))
            | (Self::Set(a), Self::Set(b)) => a.partial_cmp(b),
            (Self::Record { def: a, fields: x }, Self::Record { def: b, fields: y }) if a == b => {
                x.partial_cmp(y)
            }
            (
                Self::Enum {
                    def: a,
                    variant: x,
                    payload: p,
                },
                Self::Enum {
                    def: b,
                    variant: y,
                    payload: q,
                },
            ) if a == b => {
                if x == y {
                    p.partial_cmp(q)
                } else {
                    Some(x.cmp(y))
                }
            }
            (Self::Map(a), Self::Map(b)) | (Self::HashMap(a), Self::HashMap(b)) => a.partial_cmp(b),
            (Self::Object(a), Self::Object(b))
            | (Self::Frozen(a), Self::Frozen(b))
            | (Self::Handle(a), Self::Handle(b)) => Some(a.cmp(b)),
            (Self::Cap(a), Self::Cap(b)) => Some(a.cmp(b)),
            (Self::Region(a), Self::Region(b)) => Some(a.cmp(b)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scalar_order_nan_and_structural_values() {
        assert!(Value::string("\u{e000}") < Value::string("\u{10000}"));
        assert!(Value::string("😀") < Value::string("😁"));
        assert_ne!(Value::Float(f64::NAN), Value::Float(f64::NAN));
        assert_eq!(Value::Float(f64::NAN).partial_cmp(&Value::Float(0.0)), None);
        assert!(
            Value::List((vec![Value::int(1)]).into())
                < Value::List((vec![Value::int(1), Value::int(0)]).into())
        );
        assert_eq!(Value::ok(Value::int(7)), Value::ok(Value::int(7)));
        assert_ne!(
            Value::Object(HeapRef {
                index: 0,
                generation: 1
            }),
            Value::Object(HeapRef {
                index: 1,
                generation: 1
            })
        );
    }
}

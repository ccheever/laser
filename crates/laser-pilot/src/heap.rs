use crate::{
    fault::{RuntimeResult, Trap},
    place::{Environment, Place, Projection},
    value::*,
};
use laser_core::Json;
use laser_sema::DefId;
use laser_syntax::ast::{Block, ClosureParam, Expr};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::Arc,
};

#[derive(Clone, Debug)]
pub enum FutureKind {
    Body {
        block: Arc<Block>,
        env: Environment,
    },
    Hole(laser_core::Span),
    Function {
        def: DefId,
        decl: Arc<laser_syntax::ast::FnDecl>,
        env: Environment,
        type_args: std::collections::HashMap<DefId, laser_sema::Ty>,
        read_scope: Option<u64>,
    },
    Runtime {
        resource: ResRef,
        operation: String,
    },
    InstanceCall {
        resource: ResRef,
        request: Value,
    },
    Yield,
    Sleep {
        cap: CapRef,
        ms: i128,
    },
    Fetch {
        cap: CapRef,
        request: Value,
    },
    Join {
        task: TaskId,
        resource: ResRef,
    },
    Close {
        resource: ResRef,
        future: HeapRef,
        owner: Option<Place>,
    },
}

impl FutureKind {
    pub fn references(&self, out: &mut Vec<HeapRef>) {
        match self {
            Self::Body { env, .. } | Self::Function { env, .. } => {
                for place in env.iter().flat_map(|f| f.values()) {
                    place.references(out);
                }
            }
            Self::InstanceCall { resource, request } => {
                out.push(*resource);
                request.references(out);
            }
            Self::Runtime { resource, .. } => out.push(*resource),
            Self::Fetch { request, .. } => request.references(out),
            Self::Join { resource, .. } => out.push(*resource),
            Self::Close {
                resource,
                future,
                owner,
            } => {
                out.extend([*resource, *future]);
                if let Some(owner) = owner {
                    owner.references(out);
                }
            }
            _ => {}
        }
    }
}

#[derive(Clone, Debug)]
pub struct Resource {
    pub def: DefId,
    pub fields: Vec<(String, Value)>,
    pub closed: bool,
    pub fenced: bool,
    pub owner: TaskId,
    pub children: Vec<TaskId>,
    pub resources: Vec<ResRef>,
    pub retained: Vec<HeapRef>,
    pub task: Option<TaskId>,
    pub is_scope: bool,
}

#[derive(Clone, Debug)]
pub enum Payload {
    OperationBuffer(Value),
    CompletionToken {
        fenced: bool,
    },
    Object(Value),
    Frozen(Value),
    Resource(Resource),
    BoundMethod {
        def: DefId,
        receiver: Place,
        env: Environment,
    },
    Closure {
        modes: Vec<laser_syntax::ast::ParamMode>,
        params: Vec<ClosureParam>,
        body: Arc<Expr>,
        env: Environment,
    },
    Future(Option<FutureKind>),
    Cell(Option<Value>),
}

#[derive(Clone, Debug)]
pub struct Slot {
    pub generation: u64,
    pub payload: Payload,
}

impl Slot {
    pub fn kind(&self) -> &'static str {
        match self.payload {
            Payload::OperationBuffer(_) => "buffer",
            Payload::CompletionToken { .. } => "token",
            Payload::Object(_) => "object",
            Payload::Frozen(_) => "frozen",
            Payload::Resource(_) => "resource",
            Payload::Closure { .. } | Payload::BoundMethod { .. } => "closure",
            Payload::Future(_) => "future",
            Payload::Cell(_) => "local",
        }
    }
    pub fn references(&self) -> Vec<HeapRef> {
        let mut out = Vec::new();
        match &self.payload {
            Payload::OperationBuffer(v)
            | Payload::Object(v)
            | Payload::Frozen(v)
            | Payload::Cell(Some(v)) => v.references(&mut out),
            Payload::Resource(r) => {
                for (_, v) in &r.fields {
                    v.references(&mut out);
                }
                out.extend(r.resources.iter().copied());
                out.extend(r.retained.iter().copied());
            }
            Payload::BoundMethod { receiver, env, .. } => {
                receiver.references(&mut out);
                for place in env.iter().flat_map(|f| f.values()) {
                    place.references(&mut out);
                }
            }
            Payload::Closure { env, .. } => {
                for place in env.iter().flat_map(|f| f.values()) {
                    place.references(&mut out);
                }
            }
            Payload::Future(Some(kind)) => kind.references(&mut out),
            _ => {}
        }
        out
    }
}

#[derive(Clone, Debug, Default)]
pub struct Heap {
    pub slots: Vec<Slot>,
    pub generation: u64,
    // Set by the first partial move. Until then no value anywhere contains
    // `Value::Moved`, so reads skip the walk over their whole structure.
    pub(crate) holes: bool,
}

impl Heap {
    pub fn alloc(&mut self, payload: Payload) -> HeapRef {
        let r = HeapRef {
            index: self.slots.len(),
            generation: self.generation,
        };
        self.slots.push(Slot {
            generation: r.generation,
            payload,
        });
        r
    }
    pub fn object(&mut self, def: DefId, fields: Vec<(String, Value)>) -> Value {
        Value::Object(self.alloc(Payload::Object(Value::Record { def, fields })))
    }
    pub fn frozen(&mut self, value: Value) -> Value {
        Value::Frozen(self.alloc(Payload::Frozen(value)))
    }
    pub fn cell(&mut self, value: Value) -> Place {
        Place::root(self.alloc(Payload::Cell(Some(value))))
    }
    pub fn get(&self, r: HeapRef) -> RuntimeResult<&Slot> {
        self.slots
            .get(r.index)
            .filter(|s| s.generation == r.generation)
            .ok_or_else(|| Trap::new("E_USE_AFTER_MOVE", "stale heap reference"))
    }
    pub fn get_mut(&mut self, r: HeapRef) -> RuntimeResult<&mut Slot> {
        self.slots
            .get_mut(r.index)
            .filter(|s| s.generation == r.generation)
            .ok_or_else(|| Trap::new("E_USE_AFTER_MOVE", "stale heap reference"))
    }
    pub fn resource(&self, r: ResRef) -> RuntimeResult<&Resource> {
        if let Payload::Resource(r) = &self.get(r)?.payload {
            Ok(r)
        } else {
            Err(Trap::type_error("resource"))
        }
    }
    pub fn resource_mut(&mut self, r: ResRef) -> RuntimeResult<&mut Resource> {
        if let Payload::Resource(r) = &mut self.get_mut(r)?.payload {
            Ok(r)
        } else {
            Err(Trap::type_error("resource"))
        }
    }
    pub fn read(&self, place: &Place) -> RuntimeResult<Value> {
        self.with_initialized(place, |value| Ok(value.clone()))
    }
    // `read` without the copy: fails exactly when `read` would.
    pub(crate) fn with_initialized<R>(
        &self,
        place: &Place,
        f: impl FnOnce(&Value) -> RuntimeResult<R>,
    ) -> RuntimeResult<R> {
        self.with_place(place, |value| {
            if self.holes {
                ensure_initialized(value)?;
            }
            f(value)
        })
    }
    // Projection resolution may inspect aggregate structure without reading its
    // fields. Only the final selected place is validated for moves and loans.
    pub(crate) fn inspect_place(&self, place: &Place) -> RuntimeResult<Value> {
        self.with_place(place, |value| Ok(value.clone()))
    }
    // Resolves the place by reference so callers copy only what they keep;
    // cloning the root first made every element access copy its whole list.
    pub(crate) fn with_place<R>(
        &self,
        place: &Place,
        f: impl FnOnce(&Value) -> RuntimeResult<R>,
    ) -> RuntimeResult<R> {
        self.with_place_checked(place, true, f)
    }
    // @ref LLP 0007#checked-assignment-places--2026-10-23 — P59
    // A valid destination may be a moved leaf being reinitialized.
    pub(crate) fn validate_place(&self, place: &Place) -> RuntimeResult<()> {
        self.with_place_checked(place, false, |_| Ok(()))
    }
    fn with_place_checked<R>(
        &self,
        place: &Place,
        read_leaf: bool,
        f: impl FnOnce(&Value) -> RuntimeResult<R>,
    ) -> RuntimeResult<R> {
        match &self.get(place.root)?.payload {
            Payload::Object(v) | Payload::Frozen(v) | Payload::Cell(Some(v)) => {
                project(v, &place.path, read_leaf, f)
            }
            Payload::Cell(None) => Err(Trap::new("E_USE_AFTER_MOVE", "value has moved")),
            Payload::Resource(r) => {
                let record = Value::Record {
                    def: r.def,
                    fields: r.fields.clone(),
                };
                project(&record, &place.path, read_leaf, f)
            }
            _ => Err(Trap::type_error("place")),
        }
    }
    pub fn write(&mut self, place: &Place, value: Value) -> RuntimeResult<()> {
        self.replace(place, value).map(drop)
    }
    // `write` that hands back the previous value instead of dropping it.
    fn replace(&mut self, place: &Place, value: Value) -> RuntimeResult<Value> {
        if place.readonly {
            return Err(Trap::new(
                "E_ACCESS_CONFLICT",
                "write through read-only view",
            ));
        }
        Ok(match &mut self.get_mut(place.root)?.payload {
            Payload::Object(v) => std::mem::replace(project_mut(v, &place.path)?, value),
            Payload::Cell(v) if place.path.is_empty() => v.replace(value).unwrap_or(Value::Moved),
            Payload::Cell(Some(v)) => std::mem::replace(project_mut(v, &place.path)?, value),
            Payload::Resource(r) => {
                let mut v = Value::Record {
                    def: r.def,
                    fields: std::mem::take(&mut r.fields),
                };
                let result = project_mut(&mut v, &place.path).map(|p| std::mem::replace(p, value));
                if let Value::Record { fields, .. } = v {
                    r.fields = fields;
                }
                result?
            }
            Payload::Frozen(_) => {
                return Err(Trap::new(
                    "E_ACCESS_CONFLICT",
                    "frozen payload is immutable",
                ));
            }
            _ => return Err(Trap::new("E_USE_AFTER_MOVE", "write into a moved place")),
        })
    }
    pub fn take(&mut self, place: &Place) -> RuntimeResult<Value> {
        self.with_initialized(place, |_| Ok(()))?;
        if place.readonly {
            return Err(Trap::new(
                "E_ACCESS_CONFLICT",
                "move through a read-only view",
            ));
        }
        if place.path.is_empty() {
            if let Payload::Cell(v) = &mut self.get_mut(place.root)?.payload {
                return v
                    .take()
                    .ok_or_else(|| Trap::new("E_USE_AFTER_MOVE", "value already moved"));
            }
        }
        let value = self.replace(place, Value::Moved)?;
        self.holes = true;
        Ok(value)
    }
    // Moves a builtin's receiver out for one call; `give_back` returns it
    // before the program can observe the hole, so read-only places allow it.
    pub(crate) fn lend(&mut self, place: &Place) -> RuntimeResult<Value> {
        let mut place = place.clone();
        place.readonly = false;
        self.take(&place)
    }
    pub(crate) fn give_back(&mut self, place: &Place, value: Value) -> RuntimeResult<()> {
        let mut place = place.clone();
        place.readonly = false;
        self.write(&place, value)
    }
    pub(crate) fn structural_hash(&self, value: &Value) -> u64 {
        let mut hash = laser_core::sha256::Sha256::new();
        hash.update(self.structural_json(value).to_string_compact().as_bytes());
        u64::from_le_bytes(hash.finish()[..8].try_into().unwrap())
    }
    pub fn equal(&self, a: &Value, b: &Value) -> bool {
        match (a.unjson(), b.unjson()) {
            (Value::Float(x), Value::Float(y)) => x == y,
            (Value::List(a), Value::List(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| self.equal(x, y))
            }
            (Value::Tuple(a), Value::Tuple(b))
            | (Value::HashSet(a), Value::HashSet(b))
            | (Value::Set(a), Value::Set(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| self.equal(x, y))
            }
            (Value::Record { def: a, fields: x }, Value::Record { def: b, fields: y }) => {
                a == b
                    && x.len() == y.len()
                    && x.iter()
                        .zip(y)
                        .all(|((k, v), (l, w))| k == l && self.equal(v, w))
            }
            (
                Value::Enum {
                    def: a,
                    variant: i,
                    payload: x,
                },
                Value::Enum {
                    def: b,
                    variant: j,
                    payload: y,
                },
            ) => {
                a == b
                    && i == j
                    && x.len() == y.len()
                    && x.iter().zip(y).all(|(v, w)| self.equal(v, w))
            }
            (Value::Map(a), Value::Map(b)) | (Value::HashMap(a), Value::HashMap(b)) => {
                a.len() == b.len()
                    && a.iter()
                        .zip(b)
                        .all(|((k, v), (l, w))| self.equal(k, l) && self.equal(v, w))
            }
            (Value::Frozen(a), Value::Frozen(b)) => match (self.get(*a), self.get(*b)) {
                (
                    Ok(Slot {
                        payload: Payload::Frozen(a),
                        ..
                    }),
                    Ok(Slot {
                        payload: Payload::Frozen(b),
                        ..
                    }),
                ) => self.equal(a, b),
                _ => false,
            },
            _ => a == b,
        }
    }
    pub fn compare(&self, a: &Value, b: &Value) -> RuntimeResult<Ordering> {
        fn seq(heap: &Heap, a: &[Value], b: &[Value]) -> RuntimeResult<Ordering> {
            for (x, y) in a.iter().zip(b) {
                let c = heap.compare(x, y)?;
                if c != Ordering::Equal {
                    return Ok(c);
                }
            }
            Ok(a.len().cmp(&b.len()))
        }
        match (a.unjson(), b.unjson()) {
            (Value::Float(_), _) | (_, Value::Float(_)) => {
                Err(Trap::type_error("Ord value (floats require total_cmp)"))
            }
            (Value::Frozen(a), Value::Frozen(b)) => {
                match (&self.get(*a)?.payload, &self.get(*b)?.payload) {
                    (Payload::Frozen(a), Payload::Frozen(b)) => self.compare(a, b),
                    _ => Err(Trap::type_error("frozen payload")),
                }
            }
            (Value::List(a), Value::List(b)) => seq(self, a, b),
            (Value::Tuple(a), Value::Tuple(b))
            | (Value::HashSet(a), Value::HashSet(b))
            | (Value::Set(a), Value::Set(b)) => seq(self, a, b),
            (Value::Record { def: a, fields: x }, Value::Record { def: b, fields: y })
                if a == b =>
            {
                seq(
                    self,
                    &x.iter().map(|(_, v)| v.clone()).collect::<Vec<_>>(),
                    &y.iter().map(|(_, v)| v.clone()).collect::<Vec<_>>(),
                )
            }
            (
                Value::Enum {
                    def: a,
                    variant: i,
                    payload: x,
                },
                Value::Enum {
                    def: b,
                    variant: j,
                    payload: y,
                },
            ) if a == b => {
                if i == j {
                    seq(self, x, y)
                } else {
                    Ok(i.cmp(j))
                }
            }
            (Value::Map(a), Value::Map(b)) | (Value::HashMap(a), Value::HashMap(b)) => {
                for ((k, v), (l, w)) in a.iter().zip(b) {
                    let c = self.compare(k, l)?;
                    if c != Ordering::Equal {
                        return Ok(c);
                    }
                    let c = self.compare(v, w)?;
                    if c != Ordering::Equal {
                        return Ok(c);
                    }
                }
                Ok(a.len().cmp(&b.len()))
            }
            _ => a
                .partial_cmp(b)
                .ok_or_else(|| Trap::type_error("matching Ord values")),
        }
    }
    pub fn structural_json(&self, value: &Value) -> Json {
        let value = value.unjson();
        match value {
            Value::Frozen(r) => match self.get(*r) {
                Ok(Slot {
                    payload: Payload::Frozen(v),
                    ..
                }) => self.structural_json(v),
                _ => Json::Null,
            },
            Value::List(xs) => Json::Array(xs.iter().map(|v| self.structural_json(v)).collect()),
            Value::Tuple(xs) | Value::Set(xs) | Value::HashSet(xs) => {
                Json::Array(xs.iter().map(|v| self.structural_json(v)).collect())
            }
            Value::Map(xs) | Value::HashMap(xs) => Json::Array(
                xs.iter()
                    .map(|(k, v)| {
                        Json::Array(vec![self.structural_json(k), self.structural_json(v)])
                    })
                    .collect(),
            ),
            Value::Record { fields, .. } => Json::Object(
                fields
                    .iter()
                    .map(|(n, v)| (n.clone(), self.structural_json(v)))
                    .collect(),
            ),
            Value::Enum {
                def,
                variant,
                payload,
            } => {
                let mut j = Json::object();
                j.set("type", def.0 as i64);
                j.set("variant", *variant as i64);
                j.set(
                    "payload",
                    Json::Array(payload.iter().map(|v| self.structural_json(v)).collect()),
                );
                j
            }
            _ => value.plain_json(),
        }
    }
    pub fn search(
        &self,
        values: &[(Value, Value)],
        key: &Value,
    ) -> RuntimeResult<Result<usize, usize>> {
        self.compare(key, key)?;
        let (mut lo, mut hi) = (0, values.len());
        while lo < hi {
            let m = (lo + hi) / 2;
            match self.compare(&values[m].0, key)? {
                Ordering::Less => lo = m + 1,
                Ordering::Greater => hi = m,
                Ordering::Equal => return Ok(Ok(m)),
            }
        }
        Ok(Err(lo))
    }
    pub fn reachable(&self, roots: &[HeapRef], limit: usize) -> (BTreeSet<usize>, bool) {
        let mut seen = BTreeSet::new();
        let mut pending = VecDeque::from(roots.to_vec());
        while let Some(r) = pending.pop_front() {
            if seen.contains(&r.index) {
                continue;
            }
            let Ok(slot) = self.get(r) else {
                continue;
            };
            if seen.len() == limit {
                return (seen, true);
            }
            seen.insert(r.index);
            pending.extend(slot.references());
        }
        (seen, false)
    }
    pub fn retention(&self, root: &Value, limit: usize) -> Json {
        let mut refs = Vec::new();
        root.references(&mut refs);
        let (seen, truncated) = self.reachable(&refs, limit);
        let mut j = Json::object();
        j.set("reachable", seen.len() as i64);
        j.set("objects", self.descriptions(&seen));
        j.set("truncated", truncated);
        j
    }
    fn descriptions(&self, ids: &BTreeSet<usize>) -> Json {
        Json::Array(
            ids.iter()
                .map(|i| {
                    let s = &self.slots[*i];
                    let mut j = Json::object();
                    j.set("id", *i as i64);
                    j.set("kind", s.kind());
                    let def = match &s.payload {
                        Payload::Object(Value::Record { def, .. })
                        | Payload::Frozen(Value::Record { def, .. }) => Some(*def),
                        Payload::Resource(r) => Some(r.def),
                        _ => None,
                    };
                    j.set(
                        "type",
                        def.map(|d| Json::from(d.0 as i64)).unwrap_or(Json::Null),
                    );
                    j
                })
                .collect(),
        )
    }
    // @ref LLP 0007#summary — tracing alone cannot detect unreachable RC cycles
    pub fn census(&self, roots: &[HeapRef]) -> Json {
        let (live, _) = self.reachable(roots, usize::MAX);
        let mut remaining: BTreeSet<_> = (0..self.slots.len())
            .filter(|i| !live.contains(i))
            .collect();
        let mut counts = BTreeMap::<usize, usize>::new();
        for i in &remaining {
            for r in self.slots[*i].references() {
                if remaining.contains(&r.index) && self.get(r).is_ok() {
                    *counts.entry(r.index).or_default() += 1;
                }
            }
        }
        let mut zero: VecDeque<_> = remaining
            .iter()
            .filter(|i| counts.get(i).copied().unwrap_or(0) == 0)
            .copied()
            .collect();
        while let Some(i) = zero.pop_front() {
            if !remaining.remove(&i) {
                continue;
            }
            for r in self.slots[i].references() {
                if remaining.contains(&r.index) && self.get(r).is_ok() {
                    let n = counts.get_mut(&r.index).expect("counted edge");
                    *n -= 1;
                    if *n == 0 {
                        zero.push_back(r.index);
                    }
                }
            }
        }
        // Count cyclic components, retaining their downstream garbage in unreachable_cycle_objects.
        let cycles = cyclic_components(self, &remaining);
        let mut j = Json::object();
        j.set("live", live.len() as i64);
        j.set(
            "collectable",
            (self.slots.len() - live.len() - remaining.len()) as i64,
        );
        j.set("unreachable_cycles", cycles as i64);
        j.set("unreachable_cycle_objects", self.descriptions(&remaining));
        j
    }
}

fn cyclic_components(heap: &Heap, remaining: &BTreeSet<usize>) -> usize {
    // Iterative Kosaraju avoids overflowing the host stack on long object chains.
    let mut seen = BTreeSet::new();
    let mut order = Vec::new();
    let mut reverse = BTreeMap::<usize, Vec<usize>>::new();
    for i in remaining {
        for r in heap.slots[*i].references() {
            if remaining.contains(&r.index) {
                reverse.entry(r.index).or_default().push(*i);
            }
        }
    }
    for start in remaining {
        let mut stack = vec![(*start, false)];
        while let Some((i, exit)) = stack.pop() {
            if exit {
                order.push(i);
                continue;
            }
            if !seen.insert(i) {
                continue;
            }
            stack.push((i, true));
            for r in heap.slots[i].references() {
                if remaining.contains(&r.index) {
                    stack.push((r.index, false));
                }
            }
        }
    }
    seen.clear();
    let mut count = 0;
    for start in order.into_iter().rev() {
        if seen.contains(&start) {
            continue;
        }
        let mut stack = vec![start];
        let mut component = Vec::new();
        while let Some(i) = stack.pop() {
            if !seen.insert(i) {
                continue;
            }
            component.push(i);
            stack.extend(reverse.get(&i).into_iter().flatten().copied());
        }
        if component.len() > 1
            || heap.slots[start]
                .references()
                .iter()
                .any(|r| r.index == start)
        {
            count += 1;
        }
    }
    count
}

fn ensure_initialized(value: &Value) -> RuntimeResult<()> {
    match value {
        Value::Moved => return Err(Trap::new("E_USE_AFTER_MOVE", "value has moved")),
        Value::List(xs) => {
            for v in xs {
                ensure_initialized(v)?;
            }
        }
        Value::Tuple(xs)
        | Value::Set(xs)
        | Value::HashSet(xs)
        | Value::Enum { payload: xs, .. } => {
            for v in xs {
                ensure_initialized(v)?;
            }
        }
        Value::Record { fields, .. } => {
            for (_, v) in fields {
                ensure_initialized(v)?;
            }
        }
        Value::Map(xs) | Value::HashMap(xs) => {
            for (k, v) in xs {
                ensure_initialized(k)?;
                ensure_initialized(v)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn project<R>(
    value: &Value,
    path: &[Projection],
    read_leaf: bool,
    f: impl FnOnce(&Value) -> RuntimeResult<R>,
) -> RuntimeResult<R> {
    if (read_leaf || !path.is_empty()) && matches!(value, Value::Moved) {
        return Err(Trap::new("E_USE_AFTER_MOVE", "value has moved"));
    }
    let Some((first, rest)) = path.split_first() else {
        return f(value);
    };
    if let (Value::Bytes(_) | Value::Str(_), Projection::Index(i)) = (value, first) {
        let xs = match value {
            Value::Bytes(xs) => xs.as_ref(),
            Value::Str(s) => s.as_bytes(),
            _ => unreachable!(),
        };
        let byte = xs
            .get(*i)
            .ok_or_else(|| Trap::new("E_INDEX_OUT_OF_RANGE", "byte index out of range"))?;
        return project(
            &Value::Int {
                kind: laser_sema::types::IntKind::U8,
                value: *byte as i128,
            },
            rest,
            read_leaf,
            f,
        );
    }
    let next = match (value, first) {
        (Value::Record { fields, .. }, Projection::Field(n)) => {
            fields.iter().find(|(k, _)| k == n).map(|(_, v)| v)
        }
        (Value::List(xs), Projection::Index(i)) => xs.get(*i),
        (Value::Tuple(xs), Projection::Index(i)) => xs.get(*i),
        (Value::Map(xs) | Value::HashMap(xs), Projection::Key(key)) => {
            xs.iter().find(|(k, _)| k == key).map(|(_, v)| v)
        }
        _ => None,
    }
    .ok_or_else(|| Trap::new("E_INDEX_OUT_OF_RANGE", "missing field, index, or map key"))?;
    project(next, rest, read_leaf, f)
}
fn project_mut<'a>(value: &'a mut Value, path: &[Projection]) -> RuntimeResult<&'a mut Value> {
    let Some((first, rest)) = path.split_first() else {
        return Ok(value);
    };
    let next = match (value, first) {
        (Value::Record { fields, .. }, Projection::Field(n)) => {
            fields.iter_mut().find(|(k, _)| k == n).map(|(_, v)| v)
        }
        (Value::List(xs), Projection::Index(i)) => xs.get_mut(*i),
        (Value::Tuple(xs), Projection::Index(i)) => xs.get_mut(*i),
        (Value::Map(xs) | Value::HashMap(xs), Projection::Key(key)) => {
            xs.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v)
        }
        _ => None,
    }
    .ok_or_else(|| Trap::new("E_INDEX_OUT_OF_RANGE", "missing field, index, or map key"))?;
    project_mut(next, rest)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moved_indexed_destination_can_be_reinitialized() {
        let mut heap = Heap::default();
        let mut place = heap.cell(Value::List(vec![Value::Moved].into()));
        place.path.push(Projection::Index(0));
        heap.validate_place(&place).unwrap();
        assert_eq!(heap.read(&place).unwrap_err().code, "E_USE_AFTER_MOVE");
        heap.write(&place, Value::Bool(true)).unwrap();
        assert!(matches!(heap.read(&place).unwrap(), Value::Bool(true)));
        place.path.push(Projection::Index(0));
        assert!(heap.validate_place(&place).is_err());
    }
    #[test]
    fn orphan_cycle_and_broken_edge() {
        let mut heap = Heap::default();
        let a = heap.object(BOX, vec![("value".into(), Value::Unit)]);
        let root = a.reference().unwrap();
        let cell = heap.cell(a);
        let body = Expr {
            id: laser_core::NodeId::DUMMY,
            span: laser_core::Span::new(laser_core::FileId(0), 0, 0),
            kind: laser_syntax::ast::ExprKind::Lit(laser_syntax::ast::Lit::Unit),
        };
        let closure = Value::Closure(heap.alloc(Payload::Closure {
            modes: vec![],
            params: vec![],
            body: Arc::new(body),
            env: vec![BTreeMap::from([("a".into(), cell)]).into()],
        }));
        let p = Place {
            root,
            path: vec![Projection::Field("value".into())],
            readonly: false,
            loans: vec![],
            read_scopes: vec![],
            range: None,
        };
        heap.write(&p, closure).unwrap();
        assert_eq!(
            heap.census(&[])
                .get("unreachable_cycles")
                .and_then(Json::as_i64),
            Some(1)
        );
        assert_eq!(
            heap.census(&[root])
                .get("unreachable_cycles")
                .and_then(Json::as_i64),
            Some(0)
        );
        heap.write(&p, Value::Unit).unwrap();
        assert_eq!(
            heap.census(&[])
                .get("unreachable_cycles")
                .and_then(Json::as_i64),
            Some(0)
        );
    }
    #[test]
    fn frozen_equality_is_structural() {
        let mut heap = Heap::default();
        let a = heap.frozen(Value::List((vec![Value::int(1)]).into()));
        let b = heap.frozen(Value::List((vec![Value::int(1)]).into()));
        assert!(heap.equal(&a, &b));
    }
}

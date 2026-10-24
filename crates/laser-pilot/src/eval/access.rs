use super::{EvalResult, Evaluator};
use crate::{
    fault::{RuntimeResult, Trap},
    place::{Place, ReservationKind},
    value::*,
    world::World,
};
use laser_syntax::ast::*;
use std::collections::BTreeSet;

impl World {
    pub(crate) fn reservation_mark(&self) -> u64 {
        self.reservations.last().map_or(0, |r| r.id + 1)
    }
    pub(crate) fn release_call_reservations(&mut self, mark: u64) {
        let protected: BTreeSet<_> = self
            .read_scopes
            .values()
            .flat_map(|s| s.values().copied())
            .chain(self.view_loans.iter().copied())
            .collect();
        self.reservations
            .retain(|r| r.id < mark || protected.contains(&r.id));
    }
    pub(crate) fn begin_read(&mut self) -> u64 {
        let id = self.next_read_scope;
        self.next_read_scope += 1;
        self.read_scopes.insert(id, Default::default());
        id
    }
    // @ref LLP 0001.019#2-read-only-access-a-read-mode-enforced-by-what-the-scope-touched — each nested call owns its first-touch loans
    pub(crate) fn touch_read(
        &mut self,
        task: TaskId,
        scope: u64,
        object: HeapRef,
    ) -> RuntimeResult<()> {
        if self
            .read_scopes
            .get(&scope)
            .is_some_and(|s| s.contains_key(&object))
        {
            return Ok(());
        }
        let place = Place::root(object);
        let id = self.reserve_checked(&place, ReservationKind::Read)?;
        self.read_scopes
            .get_mut(&scope)
            .ok_or_else(|| Trap::type_error("live read scope"))?
            .insert(object, id);
        let count = self.read_scopes[&scope].len();
        self.trace.emit(
            task,
            "reservation",
            [
                ("action", "acquire".into()),
                ("mode", "read".into()),
                ("scope", (scope as i64).into()),
                ("owner", (object.index as i64).into()),
                ("acquisitions", (count as i64).into()),
            ],
        );
        Ok(())
    }
    pub(crate) fn end_read(&mut self, scope: u64) {
        if let Some(loans) = self.read_scopes.remove(&scope) {
            for id in loans.values() {
                self.release(Some(*id));
            }
        }
    }
    pub(crate) fn reserve_checked(
        &mut self,
        place: &Place,
        kind: ReservationKind,
    ) -> RuntimeResult<u64> {
        if kind == ReservationKind::Exclusive {
            self.check_write(place, false)?;
        } else {
            self.check_read(place)?;
            self.heap.with_initialized(place, |_| Ok(()))?;
        }
        Ok(self.reserve(place, kind).expect("reservation id"))
    }
}

impl Evaluator<'_> {
    // Only checked read-valued expressions propagate permissions. In particular,
    // computing a fresh object from a scalar read must not taint the new object.
    pub(super) fn read_binding_scopes(&self, expr: &Expr) -> Vec<u64> {
        if !self.program.node(expr.id).read_path {
            return vec![];
        }
        let mut scopes = vec![];
        super::contracts::visit(expr, &mut |e| {
            if !self.program.node(e.id).read_path {
                return;
            }
            if let ExprKind::Path(p) = &e.kind {
                if let Some(place) = p.segments.first().and_then(|s| self.lookup(&s.name.name)) {
                    scopes.extend(place.read_scopes);
                }
            }
        });
        scopes.sort_unstable();
        scopes.dedup();
        scopes
    }
    pub(super) fn make_view(
        &mut self,
        mut place: Place,
        start: usize,
        len: usize,
        exclusive: bool,
    ) -> EvalResult {
        let value = self.cx.world().heap.inspect_place(&place)?;
        if let Value::View {
            place: owner,
            start: offset,
            len: size,
        } = value
        {
            if start > size || len > size - start {
                return Err(Trap::new("E_INDEX_OUT_OF_RANGE", "view range out of bounds").into());
            }
            return self.make_view(*owner, offset + start, len, exclusive);
        }
        let size = match &value {
            Value::List(xs) => xs.len(),
            Value::Bytes(xs) => xs.len(),
            Value::Str(s) => s.len(),
            _ => return Err(Trap::type_error("list or bytes backing").into()),
        };
        if start > size || len > size - start {
            return Err(Trap::new("E_INDEX_OUT_OF_RANGE", "view range out of bounds").into());
        }
        // @ref LLP 0001.002#83-borrows-are-second-class-the-one-rule — disjoint ranges coexist, replacing their backing still overlaps
        place.range = Some(start..start + len);
        self.cx.world().read(&place)?;
        let immutable = matches!(value, Value::Bytes(_) | Value::Str(_));
        if immutable {
            // Immutable payloads can live in replaceable fields. Retain the
            // payload's Arc, not the mutable slot that happened to contain it.
            place = self.cx.world_mut().heap.cell(value);
        } else {
            let kind = if exclusive {
                ReservationKind::Exclusive
            } else {
                ReservationKind::Read
            };
            let id = self.cx.world_mut().reserve_checked(&place, kind)?;
            self.cx.world_mut().view_loans.insert(id);
            place.loans.push(id);
            let task = self.cx.task;
            self.cx.world_mut().trace.emit(
                task,
                "reservation",
                [
                    ("action", "acquire".into()),
                    ("mode", if exclusive { "exclusive" } else { "view" }.into()),
                    ("owner", (place.root.index as i64).into()),
                    ("loan", (id as i64).into()),
                ],
            );
        }
        place.readonly |= !exclusive;
        Ok(Value::View {
            place: Box::new(place),
            start,
            len,
        })
    }
    pub(super) fn materialize_view(&self, value: &Value) -> RuntimeResult<Value> {
        let Value::View { place, start, len } = value else {
            return Ok(value.clone());
        };
        match self.cx.world().read(place)? {
            Value::Str(s) => s
                .as_bytes()
                .get(*start..start + len)
                .map(|xs| Value::Bytes(xs.into()))
                .ok_or_else(|| Trap::new("E_INDEX_OUT_OF_RANGE", "view backing range")),
            Value::Bytes(xs) => xs
                .get(*start..start + len)
                .map(|xs| Value::Bytes(xs.into()))
                .ok_or_else(|| Trap::new("E_INDEX_OUT_OF_RANGE", "view backing range")),
            Value::List(xs) => xs
                .get(*start..start + len)
                .map(|xs| Value::List((xs.to_vec()).into()))
                .ok_or_else(|| Trap::new("E_INDEX_OUT_OF_RANGE", "view backing range")),
            _ => Err(Trap::type_error("view backing")),
        }
    }
    // `materialize_view`'s checks without copying the range: the view's length.
    pub(super) fn view_len(&self, value: &Value) -> RuntimeResult<Option<usize>> {
        let Value::View { place, start, len } = value else {
            return Ok(None);
        };
        self.cx.world().check_read(place)?;
        self.cx.world().heap.with_initialized(place, |backing| {
            let size = match backing {
                Value::Bytes(xs) => xs.len(),
                Value::Str(s) => s.len(),
                Value::List(xs) => xs.len(),
                _ => return Err(Trap::type_error("view backing")),
            };
            if start + len > size {
                return Err(Trap::new("E_INDEX_OUT_OF_RANGE", "view backing range"));
            }
            Ok(Some(*len))
        })
    }
    // @ref LLP 0001.019#1-zero-copy-apis-a-view-result-with-exactly-one-origin — the result loan survives call cleanup and return delivery
    pub(super) fn result_view(&mut self, def: laser_sema::DefId, value: Value) -> EvalResult {
        let Some(origin) = self.program.tables.view_origins.get(&def) else {
            return Ok(value);
        };
        let mode = origin.mode;
        let mutable = matches!(
            self.program.tables.fn_sigs[&def].ret,
            laser_sema::Ty::View { mutable: true, .. }
        );
        self.view_result_mode(value, mode, mutable)
    }
    pub(super) fn view_result_mode(
        &mut self,
        value: Value,
        mode: ParamMode,
        mutable: bool,
    ) -> EvalResult {
        let exclusive = mode == ParamMode::Inout;
        if !exclusive {
            return Ok(value);
        }
        if let Value::View {
            mut place,
            start,
            len,
        } = value
        {
            if place.loans.last().is_some_and(|id| {
                self.cx
                    .world()
                    .reservations
                    .iter()
                    .any(|r| r.id == *id && r.kind == ReservationKind::Exclusive)
            }) {
                place.readonly = !mutable;
                return Ok(Value::View { place, start, len });
            }
            if let Some(id) = place
                .loans
                .last()
                .copied()
                .filter(|id| self.cx.world().view_loans.contains(id))
            {
                self.cx.world_mut().release(Some(id));
                self.cx.world_mut().view_loans.remove(&id);
                place.loans.pop();
            }
            place.readonly = false;
            let mut value = self.make_view(*place, start, len, true)?;
            if let Value::View { place, .. } = &mut value {
                place.readonly = !mutable;
            }
            return Ok(value);
        }
        Err(Trap::type_error("checked view result").into())
    }
    pub(super) fn slice_expression(
        &mut self,
        base: &Expr,
        range: &Expr,
        exclusive: bool,
    ) -> EvalResult {
        let place = if self.is_place(base) {
            self.place(base)?
        } else {
            let value = self.expr(base)?;
            self.cx.world_mut().heap.cell(value)
        };
        self.hold_place(place);
        let range = self.expr(range);
        let place = self.take_place().unwrap();
        let Value::Range {
            lo, hi, inclusive, ..
        } = range?
        else {
            unreachable!()
        };
        let start =
            usize::try_from(lo).map_err(|_| Trap::new("E_INDEX_OUT_OF_RANGE", "negative range"))?;
        let end = usize::try_from(hi)
            .ok()
            .and_then(|n| n.checked_add(usize::from(inclusive)))
            .ok_or_else(|| Trap::new("E_INDEX_OUT_OF_RANGE", "oversized range"))?;
        let len = end
            .checked_sub(start)
            .ok_or_else(|| Trap::new("E_INDEX_OUT_OF_RANGE", "reversed range"))?;
        self.make_view(place, start, len, exclusive)
    }
    pub(super) fn remember_view_bindings(&mut self, pattern: &Pattern) {
        if let Some(def) = self.program.resolved(pattern.id) {
            if self
                .program
                .tables
                .view_binding_last_uses
                .contains_key(&def)
            {
                if let Some(place) = self.program.binding_name(def).and_then(|n| self.lookup(&n)) {
                    self.view_bindings.last_mut().unwrap().insert(def, place);
                }
            }
        }
        match &pattern.kind {
            PatternKind::Binding { sub: Some(p), .. } => self.remember_view_bindings(p),
            PatternKind::Tuple(ps) | PatternKind::TupleStruct { fields: ps, .. } => {
                for p in ps {
                    self.remember_view_bindings(p);
                }
            }
            PatternKind::Record { fields, .. } => {
                for f in fields {
                    if let Some(p) = &f.pat {
                        self.remember_view_bindings(p);
                    }
                }
            }
            _ => {}
        }
    }
    pub(super) fn release_dead_views(&mut self, stmt: &Stmt, result: &Value) {
        let expired = self.program.node(stmt.id).expired_views.clone();
        for def in expired {
            let place = self
                .view_bindings
                .iter_mut()
                .rev()
                .find_map(|bindings| bindings.remove(&def));
            if let Some(place) = place {
                for frame in self.task_mut().frames.last_mut().unwrap() {
                    frame.retain(|_, p| p.root != place.root || p.path != place.path);
                }
            }
        }
        let ends = &self.program.tables.view_temporary_last_uses;
        for temporaries in &mut self.temporary_views {
            temporaries.retain(|node, _| ends.get(node) != Some(&stmt.id));
        }
        self.release_unreachable_view_loans(result);
    }
    pub(super) fn release_unreachable_view_loans(&mut self, result: &Value) {
        // The liveness walk visits every frame of every task; with no view
        // loans outstanding there is nothing it could release.
        if self.cx.world().view_loans.is_empty() {
            return;
        }
        let mut live = BTreeSet::new();
        let mut seen = BTreeSet::new();
        let heap = &self.cx.world().heap;
        view_ids(result, heap, &mut seen, &mut live);
        for value in self.temporary_views.iter().flat_map(|t| t.values()) {
            view_ids(value, heap, &mut seen, &mut live);
        }
        for task in self.cx.world().schedule.tasks.values() {
            for value in &task.operands {
                view_ids(value, heap, &mut seen, &mut live);
            }
            for place in task
                .frames
                .iter()
                .flatten()
                .flat_map(|f| f.values())
                .chain(&task.place_operands)
            {
                live.extend(&place.loans);
                let _ = heap.with_initialized(place, |value| {
                    view_ids(value, heap, &mut seen, &mut live);
                    Ok(())
                });
            }
        }
        let dead: Vec<_> = self
            .cx
            .world()
            .view_loans
            .difference(&live)
            .copied()
            .collect();
        for id in dead {
            self.cx.world_mut().view_loans.remove(&id);
            self.cx.world_mut().release(Some(id));
        }
    }
}
fn view_ids(
    value: &Value,
    heap: &crate::heap::Heap,
    seen: &mut BTreeSet<HeapRef>,
    out: &mut BTreeSet<u64>,
) {
    match value {
        Value::View { place, .. } => {
            out.extend(&place.loans);
        }
        Value::List(xs) => {
            for v in xs {
                view_ids(v, heap, seen, out);
            }
        }
        Value::Tuple(xs)
        | Value::Set(xs)
        | Value::HashSet(xs)
        | Value::Enum { payload: xs, .. } => {
            for v in xs {
                view_ids(v, heap, seen, out);
            }
        }
        Value::Record { fields, .. } => {
            for (_, v) in fields {
                view_ids(v, heap, seen, out);
            }
        }
        Value::Map(entries) | Value::HashMap(entries) => {
            for (key, value) in entries {
                view_ids(key, heap, seen, out);
                view_ids(value, heap, seen, out);
            }
        }
        Value::JsonSource { value, .. } => view_ids(value, heap, seen, out),
        Value::Object(r)
        | Value::Frozen(r)
        | Value::Resource(r)
        | Value::Handle(r)
        | Value::Task(r)
            if seen.insert(*r) =>
        {
            let _ = heap.with_initialized(&Place::root(*r), |value| {
                view_ids(value, heap, seen, out);
                Ok(())
            });
        }
        Value::Closure(r) if seen.insert(*r) => {
            if let Ok(slot) = heap.get(*r) {
                if let crate::heap::Payload::Closure { env, .. } = &slot.payload {
                    for place in env.iter().flat_map(|f| f.values()) {
                        out.extend(&place.loans);
                        let _ = heap.with_initialized(place, |v| {
                            view_ids(v, heap, seen, out);
                            Ok(())
                        });
                    }
                }
            }
        }
        _ => {}
    }
}

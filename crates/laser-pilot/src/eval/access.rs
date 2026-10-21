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
            self.read(place)?;
        }
        Ok(self.reserve(place, kind).expect("reservation id"))
    }
}

impl Evaluator<'_> {
    // LANE-STUB: consume the checker's per-expression read provenance when
    // available; this AST fallback conservatively propagates every read input.
    pub(super) fn read_binding_scopes(&self, expr: &Expr) -> Vec<u64> {
        let mut scopes = vec![];
        super::contracts::visit(expr, &mut |e| {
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
        let value = self.cx.world().read(&place)?;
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
            _ => return Err(Trap::type_error("list or bytes backing").into()),
        };
        if start > size || len > size - start {
            return Err(Trap::new("E_INDEX_OUT_OF_RANGE", "view range out of bounds").into());
        }
        let immutable = matches!(value, Value::Bytes(_));
        if !immutable {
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
            Value::Bytes(xs) => Ok(Value::Bytes(xs[*start..start + len].into())),
            Value::List(xs) => Ok(Value::List(xs[*start..start + len].to_vec())),
            _ => Err(Trap::type_error("view backing")),
        }
    }
    // @ref LLP 0001.019#1-zero-copy-apis-a-view-result-with-exactly-one-origin — the result loan survives call cleanup and return delivery
    // LANE-STUB: use the checker's resolved result origin/mode instead of At.
    pub(super) fn result_view(&mut self, decl: &FnDecl, value: Value) -> EvalResult {
        if let Some(Type {
            kind: TypeKind::At { name, inner },
            ..
        }) = &decl.ret
        {
            let inout = if name.name == "self" {
                decl.self_param
                    .as_ref()
                    .is_some_and(|s| s.mode == ParamMode::Inout)
            } else {
                decl.params
                    .iter()
                    .any(|p| p.name.name == name.name && p.mode == ParamMode::Inout)
            };
            if inout {
                if let Value::View {
                    mut place,
                    start,
                    len,
                } = value
                {
                    let own: Vec<_> = place
                        .loans
                        .last()
                        .copied()
                        .filter(|id| self.cx.world().view_loans.contains(id))
                        .into_iter()
                        .collect();
                    for id in own {
                        self.cx.world_mut().release(Some(id));
                        self.cx.world_mut().view_loans.remove(&id);
                    }
                    place.readonly = false;
                    let mut value = self.make_view(*place, start, len, true)?;
                    if let Value::View { place, .. } = &mut value {
                        place.readonly =
                            !matches!(inner.kind, TypeKind::View { mutable: true, .. });
                    }
                    return Ok(value);
                }
            }
        }
        Ok(value)
    }
    pub(super) fn slice_expression(&mut self, base: &Expr, range: &Expr) -> EvalResult {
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
        self.make_view(place, start, len, false)
    }
    pub(super) fn release_dead_views(&mut self, remaining: &[Stmt], result: &Value) {
        // LANE-STUB: use the checker's last-use facts when available. AST suffix
        // names conservatively retain outer bindings across nested blocks/loops.
        let mut names = BTreeSet::new();
        for stmt in remaining {
            visit_stmt(stmt, &mut |e| {
                if let ExprKind::Path(p) = &e.kind {
                    if let Some(s) = p.segments.first() {
                        names.insert(s.name.name.clone());
                    }
                }
            });
        }
        let mut live = BTreeSet::new();
        view_ids(result, &mut live);
        let frames = &self.task().frames;
        for (env_index, env) in frames.iter().enumerate() {
            for (frame_index, frame) in env.iter().enumerate() {
                let current = env_index + 1 == frames.len() && frame_index + 1 == env.len();
                for (name, place) in frame {
                    if !current || names.contains(name) {
                        if let Ok(value) = self.cx.world().heap.read(place) {
                            view_ids(&value, &mut live);
                        }
                    }
                }
            }
        }
        for (id, task) in &self.cx.world().schedule.tasks {
            for value in &task.operands {
                view_ids(value, &mut live);
            }
            if *id != self.cx.task {
                for place in task.frames.iter().flatten().flat_map(|f| f.values()) {
                    if let Ok(value) = self.cx.world().heap.read(place) {
                        view_ids(&value, &mut live);
                    }
                }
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
fn view_ids(value: &Value, out: &mut BTreeSet<u64>) {
    match value {
        Value::View { place, .. } => out.extend(&place.loans),
        Value::Tuple(xs) | Value::List(xs) | Value::Enum { payload: xs, .. } => {
            for v in xs {
                view_ids(v, out);
            }
        }
        Value::Record { fields, .. } => {
            for (_, v) in fields {
                view_ids(v, out);
            }
        }
        _ => {}
    }
}
fn visit_stmt(stmt: &Stmt, f: &mut impl FnMut(&Expr)) {
    match &stmt.kind {
        StmtKind::Let { init, .. } | StmtKind::Using { init, .. } => {
            super::contracts::visit(init, f)
        }
        StmtKind::Expr(expr) => super::contracts::visit(expr, f),
        StmtKind::Assign { target, value, .. } => {
            super::contracts::visit(target, f);
            super::contracts::visit(value, f);
        }
        StmtKind::Assert { cond, message } => {
            super::contracts::visit(cond, f);
            if let Some(e) = message {
                super::contracts::visit(e, f);
            }
        }
        StmtKind::Region { body, .. } | StmtKind::Provide { body, .. } => {
            for s in &body.stmts {
                visit_stmt(s, f);
            }
        }
    }
}

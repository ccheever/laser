use super::{Evaluator, Flow, program::path_name};
use crate::{
    fault::{RuntimeResult, Trap},
    place::{Place, Projection},
    value::Value,
};
use laser_syntax::ast::{Expr, ExprKind};

impl Evaluator<'_> {
    pub(crate) fn place(&mut self, expr: &Expr) -> Result<Place, Flow> {
        match &expr.kind {
            ExprKind::Path(path) => {
                if path.segments.len() == 1
                    && let Some(p) = self.path_binding(expr)
                {
                    return Ok(p);
                }
                let Some(first) = path.segments.first() else {
                    return Err(Trap::type_error("place path").into());
                };
                let mut place = self.lookup(&first.name.name).ok_or_else(|| {
                    Trap::new(
                        "E_UNRESOLVED_NAME",
                        format!("unknown local {}", path_name(path)),
                    )
                })?;
                for segment in path.segments.iter().skip(1) {
                    place = self.project(place, Projection::Field(segment.name.name.clone()))?;
                }
                Ok(place)
            }
            ExprKind::Field { base, name } => {
                let place = self.base_place(base)?;
                self.project(place, Projection::Field(name.name.clone()))
                    .map_err(Flow::from)
            }
            ExprKind::Index { base, index } => {
                let place = self.base_place(base)?;
                // Only a map base needs its entries to resolve the key.
                let value = self.cx.world().heap.with_place(&place, |v| {
                    Ok(match v {
                        Value::Map(_) | Value::HashMap(_) => v.clone(),
                        _ => Value::Unit,
                    })
                })?;
                self.temp_push(value);
                self.hold_place(place);
                let key = self.expr(index);
                let place = self.take_place();
                let value = self.temp_pop().unwrap_or(Value::Unit);
                let key = key?;
                let place = place.expect("index base in world");
                let projection = if let Value::Map(xs) = &value {
                    let key = match self.cx.world().heap.search(xs, &key)? {
                        Ok(i) => xs[i].0.clone(),
                        Err(_) => key,
                    };
                    Projection::Key(key)
                } else if let Value::HashMap(xs) = &value {
                    Projection::Key(
                        xs.iter()
                            .find(|(k, _)| self.cx.world().heap.equal(k, &key))
                            .map(|(k, _)| k.clone())
                            .unwrap_or(key),
                    )
                } else {
                    Projection::Index(key.as_index()?)
                };
                self.project(place, projection).map_err(Flow::from)
            }
            _ => Err(Trap::type_error("assignable place").into()),
        }
    }
    fn base_place(&mut self, base: &Expr) -> Result<Place, Flow> {
        if self.is_place(base) {
            return self.place(base);
        }
        let value = self.expr(base)?;
        Ok(self.cx.world_mut().heap.cell(value))
    }
    pub(crate) fn is_place(&self, expr: &Expr) -> bool {
        match &expr.kind {
            ExprKind::Path(_) => self.path_binding_ref(expr).is_some(),
            ExprKind::Index { index, .. } if matches!(index.kind, ExprKind::Range { .. }) => false,
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => self.is_place(base),
            _ => false,
        }
    }
    fn path_binding(&self, expr: &Expr) -> Option<Place> {
        self.path_binding_ref(expr).cloned()
    }
    pub(super) fn path_binding_ref(&self, expr: &Expr) -> Option<&Place> {
        let ExprKind::Path(path) = &expr.kind else {
            return None;
        };
        let node = self.program.node(expr.id);
        let path_node = self.program.node(path.id);
        if let Some(slot) = node.slot.or(path_node.slot) {
            if let Some(place) = self
                .task()
                .frames
                .last()?
                .iter()
                .rev()
                .find_map(|frame| frame.slot(slot.scope, slot.index))
            {
                return Some(place);
            }
        }
        if let Some(def) = node.resolved.or(path_node.resolved) {
            if self.program.source_less_param(def) {
                return self.lookup_ref(&format!("$def{}", def.0));
            }
        }
        // A one-segment path is the common read; borrowing its name avoids an
        // allocation per evaluation.
        let found = match path.segments.as_slice() {
            [only] => self.lookup_ref(&only.name.name),
            _ => self.lookup_ref(&path_name(path)),
        };
        found.or_else(|| {
            path.segments
                .first()
                .and_then(|p| self.lookup_ref(&p.name.name))
        })
    }
    pub(super) fn project(
        &mut self,
        mut place: Place,
        projection: Projection,
    ) -> RuntimeResult<Place> {
        // @ref LLP 0007#checker-policy-decisions-taken-during-integration--2026-10-21 — P9 permits reading an unmoved sibling
        let value = self.cx.world().heap.with_place(&place, |v| {
            Ok(match v {
                Value::View { .. }
                | Value::Object(_)
                | Value::Frozen(_)
                | Value::Resource(_)
                | Value::Handle(_)
                | Value::Task(_) => v.clone(),
                _ => Value::Unit,
            })
        })?;
        if let Value::View {
            place: backing,
            start,
            len,
        } = &value
        {
            let Projection::Index(index) = projection else {
                return Err(Trap::type_error("view index"));
            };
            if index >= *len {
                return Err(Trap::new("E_INDEX_OUT_OF_RANGE", "view index out of range"));
            }
            let mut backing = *backing.clone();
            backing.range = None;
            backing.path.push(Projection::Index(start + index));
            return Ok(backing);
        }
        if let Value::Object(r)
        | Value::Frozen(r)
        | Value::Resource(r)
        | Value::Handle(r)
        | Value::Task(r) = value
        {
            // Crossing a handle reads that handle, never the whole target record.
            self.cx.world().read(&place)?;
            place.root = r;
            place.path.clear();
            if matches!(value, Value::Object(_)) {
                let scopes = place.read_scopes.clone();
                let task = self.cx.task;
                for scope in scopes {
                    self.cx.world_mut().touch_read(task, scope, r)?;
                }
            }
            place.readonly = matches!(value, Value::Frozen(_)) || !place.read_scopes.is_empty();
        }
        place.path.push(projection);
        Ok(place)
    }
    pub(crate) fn read_expr_place(&mut self, expr: &Expr) -> super::EvalResult {
        let place = self.place(expr)?;
        if self.program.node(expr.id).moving {
            self.cx.world().check_write(&place, true)?;
            Ok(self.cx.world_mut().heap.take(&place)?)
        } else {
            Ok(self.cx.world().read(&place)?)
        }
    }
}

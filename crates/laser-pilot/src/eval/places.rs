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
                let name = path_name(path);
                if path.segments.len() == 1
                    && let Some(p) = self.path_binding(expr)
                {
                    return Ok(p);
                }
                let Some(first) = path.segments.first() else {
                    return Err(Trap::type_error("place path").into());
                };
                let mut place = self.lookup(&first.name.name).ok_or_else(|| {
                    Trap::new("E_UNRESOLVED_NAME", format!("unknown local {name}"))
                })?;
                self.checked_read_place(expr, &mut place);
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
                let value = self.cx.world().heap.inspect_place(&place)?;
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
            ExprKind::Path(_) => self.path_binding(expr).is_some(),
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => self.is_place(base),
            _ => false,
        }
    }
    fn path_binding(&self, expr: &Expr) -> Option<Place> {
        let ExprKind::Path(path) = &expr.kind else {
            return None;
        };
        if let Some(def) = self
            .program
            .resolved(expr.id)
            .or_else(|| self.program.resolved(path.id))
        {
            if let Some(name) = self.program.binding_name(def) {
                if name.starts_with("$def") {
                    return self.lookup(&name);
                }
            }
        }
        let mut place = self.lookup(&path_name(path)).or_else(|| {
            path.segments
                .first()
                .and_then(|p| self.lookup(&p.name.name))
        })?;
        self.checked_read_place(expr, &mut place);
        Some(place)
    }
    fn checked_read_place(&self, expr: &Expr, place: &mut Place) {
        if self.program.tables.read_paths.contains(&expr.id) {
            // Pattern and branch bindings may copy a handle without retaining its
            // place. The checked occurrence still belongs to this call's read scope.
            for binding in self
                .task()
                .frames
                .last()
                .into_iter()
                .flatten()
                .flat_map(|f| f.values())
            {
                place.read_scopes.extend(&binding.read_scopes);
            }
            place.read_scopes.sort_unstable();
            place.read_scopes.dedup();
        }
    }
    pub(super) fn project(
        &mut self,
        mut place: Place,
        projection: Projection,
    ) -> RuntimeResult<Place> {
        // @ref LLP 0007#checker-policy-decisions-taken-during-integration--2026-10-21 — P9 permits reading an unmoved sibling
        let value = self.cx.world().heap.inspect_place(&place)?;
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
        if self.program.tables.moves.contains(&expr.id) {
            self.cx.world().check_write(&place, true)?;
            Ok(self.cx.world_mut().heap.take(&place)?)
        } else {
            Ok(self.cx.world().read(&place)?)
        }
    }
}

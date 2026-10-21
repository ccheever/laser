use super::{Evaluator, Flow, program::path_name};
use crate::{fault::Trap, place::Place, value::Value};
use laser_syntax::ast::*;

impl Evaluator<'_> {
    pub(crate) fn match_pattern(
        &mut self,
        pat: &Pattern,
        value: &Value,
        scopes: &[u64],
    ) -> Result<Option<Vec<(String, Value)>>, Flow> {
        let mut bindings = Vec::new();
        if self.pattern(pat, value, &mut bindings, scopes)? {
            Ok(Some(bindings))
        } else {
            Ok(None)
        }
    }
    fn pattern(
        &mut self,
        pat: &Pattern,
        value: &Value,
        out: &mut Vec<(String, Value)>,
        scopes: &[u64],
    ) -> Result<bool, Flow> {
        if matches!(value, Value::JsonSource { .. })
            && !matches!(pat.kind, PatternKind::Binding { .. } | PatternKind::Wild)
        {
            return self.pattern(pat, value.unjson(), out, scopes);
        }
        Ok(match &pat.kind {
            PatternKind::Wild => true,
            PatternKind::Binding { name, sub } => {
                if let Some(sub) = sub {
                    if !self.pattern(sub, value, out, scopes)? {
                        return Ok(false);
                    }
                }
                out.push((name.name.clone(), value.clone()));
                true
            }
            PatternKind::Lit(lit) => self
                .cx
                .world()
                .heap
                .equal(&self.literal(lit, pat.id)?, value),
            PatternKind::Range { lo, hi, inclusive } => {
                let n = value.as_int()?;
                n >= *lo && if *inclusive { n <= *hi } else { n < *hi }
            }
            PatternKind::NegativeInt(magnitude) => {
                let negative = if *magnitude == 1u128 << 127 {
                    Some(i128::MIN)
                } else {
                    i128::try_from(*magnitude).ok().map(|n| -n)
                };
                negative.is_some_and(|n| value.as_int().is_ok_and(|v| v == n))
            }
            PatternKind::Tuple(patterns) => {
                if let Value::Tuple(values) = value {
                    self.patterns(patterns, values, out, scopes)?
                } else {
                    false
                }
            }
            PatternKind::Path(path) => self
                .program
                .constructor_path(path, vec![])
                .is_some_and(|v| self.same_variant(&v, value)),
            PatternKind::TupleStruct { path, fields } => {
                if let Value::Enum { payload, .. } = value {
                    if self
                        .program
                        .constructor_path(path, vec![])
                        .is_some_and(|v| self.same_variant(&v, value))
                    {
                        self.patterns(fields, payload, out, scopes)?
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
            PatternKind::Record { path, fields, .. } => {
                let record = if let Value::Object(r)
                | Value::Frozen(r)
                | Value::Resource(r)
                | Value::Handle(r) = value
                {
                    if matches!(value, Value::Object(_)) {
                        let task = self.cx.task;
                        for scope in scopes {
                            self.cx.world_mut().touch_read(task, *scope, *r)?;
                        }
                    }
                    self.cx.world().read(&Place::root(*r))?
                } else {
                    value.clone()
                };
                let values = match &record {
                    Value::Record { def, fields } => {
                        if let Some(path) = path {
                            if self
                                .program
                                .names
                                .get(&path_name(path))
                                .is_some_and(|expected| expected != def)
                            {
                                return Ok(false);
                            }
                        }
                        fields.clone()
                    }
                    Value::Enum {
                        def,
                        variant,
                        payload,
                    } => {
                        if let Some(path) = path {
                            if !self
                                .program
                                .constructor_path(path, vec![])
                                .is_some_and(|v| self.same_variant(&v, value))
                            {
                                return Ok(false);
                            }
                        }
                        let names: Vec<_> = self
                            .program
                            .enums
                            .get(def)
                            .and_then(|e| e.variants.get(*variant))
                            .and_then(|v| {
                                if let VariantPayload::Record(fields) = &v.payload {
                                    Some(fields.iter().map(|f| f.name.name.clone()).collect())
                                } else {
                                    None
                                }
                            })
                            .unwrap_or_else(|| {
                                fields.iter().map(|f| f.name.name.clone()).collect()
                            });
                        names.into_iter().zip(payload.iter().cloned()).collect()
                    }
                    _ => return Ok(false),
                };
                for field in fields {
                    let Some((_, v)) = values.iter().find(|(n, _)| *n == field.name.name) else {
                        return Ok(false);
                    };
                    if let Some(pat) = &field.pat {
                        if !self.pattern(pat, v, out, scopes)? {
                            return Ok(false);
                        }
                    } else {
                        out.push((field.name.name.clone(), v.clone()));
                    }
                }
                true
            }
        })
    }
    fn patterns(
        &mut self,
        patterns: &[Pattern],
        values: &[Value],
        out: &mut Vec<(String, Value)>,
        scopes: &[u64],
    ) -> Result<bool, Flow> {
        if patterns.len() != values.len() {
            return Ok(false);
        }
        for (p, v) in patterns.iter().zip(values) {
            if !self.pattern(p, v, out, scopes)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn same_variant(&self, a: &Value, b: &Value) -> bool {
        matches!((a,b),(Value::Enum {def:a,variant:i,..},Value::Enum {def:b,variant:j,..}) if a==b && i==j)
    }
    pub(super) fn bind_read_value(&mut self, name: String, value: Value, scopes: &[u64]) {
        self.bind(name.clone(), value);
        let frame = self
            .task_mut()
            .frames
            .last_mut()
            .unwrap()
            .last_mut()
            .unwrap();
        frame.get_mut(&name).unwrap().read_scopes = scopes.to_vec();
    }
    pub(crate) fn bind_pattern(
        &mut self,
        pat: &Pattern,
        value: Value,
        scopes: &[u64],
    ) -> Result<(), Flow> {
        let bindings = self
            .match_pattern(pat, &value, scopes)?
            .ok_or_else(|| Trap::type_error("binding pattern"))?;
        for (name, value) in bindings {
            self.bind_read_value(name, value, scopes);
        }
        Ok(())
    }
}

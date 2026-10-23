//! @ref LLP 0001.019#3-data-shaping-two-generated-declaration-forms-and-one-derive — execute checked lowering descriptors without regenerating source or identities
use super::{EvalResult, Evaluator, call::Argument};
use crate::{
    fault::{RuntimeResult, Trap},
    heap::Payload,
    place::{Environment, Place},
    value::*,
};
use laser_sema::{DefId, Ty, tables::GeneratedBody};
use laser_syntax::ast::{Form, ParamMode};
use std::collections::BTreeMap;

impl Evaluator<'_> {
    pub(super) fn generated(&mut self, def: DefId, args: &[Argument]) -> EvalResult {
        self.program.check_entry(def)?;
        let body = self.program.tables.generated_bodies[&def].clone();
        let signature = self.program.tables.fn_sigs[&def].clone();
        let value = args
            .first()
            .map(|a| self.operand(a.operand).clone())
            .ok_or_else(|| Trap::type_error("generated function argument"))?;
        match body {
            GeneratedBody::Variant { variant } => self
                .program
                .constructor_def(variant, vec![value])
                .ok_or_else(|| Trap::type_error("generated variant").into()),
            GeneratedBody::Projection { fields, .. } => {
                let source = self.generated_record(value)?;
                let mut result = Vec::new();
                for field in fields {
                    let mut value = source
                        .iter()
                        .find(|(n, _)| *n == field.source)
                        .map(|(_, v)| v.clone())
                        .ok_or_else(|| Trap::type_error("projection source field"))?;
                    // Pilot snapshots values on reads. A Clone descriptor therefore uses
                    // the same value copy as derive.clone, preserving nested handle identity.
                    if let Some(conversion) = field.conversion {
                        value = self.call_function_values(conversion, vec![value])?;
                    }
                    result.push((field.name, value));
                }
                self.generated_result(&signature.ret, result)
            }
            GeneratedBody::Patch { fields, .. } => {
                let patch = self.generated_record(value)?;
                let target = args
                    .get(1)
                    .and_then(|a| a.place.clone())
                    .ok_or_else(|| Trap::type_error("patch target place"))?;
                let current = self.cx.world().read(&target)?;
                let frozen = matches!(current, Value::Frozen(_));
                let record = match current {
                    Value::Frozen(r) => self.cx.world().read(&Place::root(r))?,
                    value => value,
                };
                let Value::Record {
                    def,
                    fields: mut values,
                } = record
                else {
                    return Err(Trap::type_error("patch target record").into());
                };
                for name in fields {
                    let value = patch
                        .iter()
                        .find(|(n, _)| n == &name)
                        .map(|(_, v)| v)
                        .ok_or_else(|| Trap::type_error("patch field"))?;
                    match value {
                        Value::Enum {
                            def: PATCH,
                            variant: 0,
                            ..
                        } => {}
                        Value::Enum {
                            def: PATCH,
                            variant: 1,
                            payload,
                        } if payload.len() == 1 => {
                            let field = values
                                .iter_mut()
                                .find(|(n, _)| n == &name)
                                .ok_or_else(|| Trap::type_error("patch target field"))?;
                            field.1 = payload[0].clone();
                        }
                        _ => return Err(Trap::type_error("Patch value").into()),
                    }
                }
                let mut value = Value::Record {
                    def,
                    fields: values,
                };
                if frozen {
                    value = self.cx.world_mut().heap.frozen(value);
                }
                self.cx.world_mut().write(&target, value, true)?;
                Ok(Value::Unit)
            }
            // @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — every field shares one receiver and retains its provided authority
            GeneratedBody::TraitAdapter { methods, .. } => {
                let receiver = self.cx.world_mut().heap.cell(value);
                let mut env = BTreeMap::new();
                for name in &signature.uses {
                    let place = self.lookup(name).ok_or_else(|| {
                        Trap::new(
                            "E_CAPABILITY_NOT_PROVIDED",
                            format!("capability {name} not provided"),
                        )
                    })?;
                    let cap = self.cx.world().read(&place)?;
                    env.insert(name.clone(), self.cx.world_mut().heap.cell(cap));
                }
                let mut fields = vec![];
                for (name, method) in methods {
                    let closure = self.cx.world_mut().heap.alloc(Payload::BoundMethod {
                        def: method,
                        receiver: receiver.clone(),
                        env: vec![env.clone().into()],
                    });
                    fields.push((name, Value::Closure(closure)));
                }
                self.generated_result(&signature.ret, fields)
            }
        }
    }
    fn generated_record(&self, value: Value) -> RuntimeResult<Vec<(String, Value)>> {
        let value = match value {
            Value::Frozen(r) => self.cx.world().read(&Place::root(r))?,
            value => value,
        };
        match value {
            Value::Record { fields, .. } => Ok(fields),
            _ => Err(Trap::type_error("generated record input")),
        }
    }
    fn generated_result(&mut self, ty: &Ty, fields: Vec<(String, Value)>) -> EvalResult {
        let Ty::Adt { def, .. } = ty else {
            return Err(Trap::type_error("generated record result").into());
        };
        let value = Value::Record { def: *def, fields };
        Ok(
            if self.program.tables.def(*def).form == Some(Form::Frozen) {
                self.cx.world_mut().heap.frozen(value)
            } else {
                value
            },
        )
    }
    pub(super) fn closure_modes(&self, r: ClosureRef) -> RuntimeResult<Vec<ParamMode>> {
        match &self.cx.world().heap.get(r)?.payload {
            Payload::Closure { modes, .. } => Ok(modes.clone()),
            Payload::BoundMethod { def, .. } => Ok(self.program.tables.fn_sigs[def]
                .params
                .iter()
                .map(|(_, m, _)| *m)
                .collect()),
            _ => Err(Trap::type_error("closure")),
        }
    }
    pub(super) fn bound_method(
        &mut self,
        def: DefId,
        receiver: Place,
        env: Environment,
        mut args: Vec<Argument>,
    ) -> EvalResult {
        let mark = self.temp_len();
        let value = self.cx.world().read(&receiver)?;
        let mut arg = self.argument(value, Some(receiver));
        if let Some(ty) = self.program.tables.method_receivers.get(&def) {
            arg.copyable = laser_sema::is_copyable(&self.program.tables, ty);
        }
        let mode = self.program.tables.fn_sigs[&def]
            .self_mode
            .unwrap_or(ParamMode::Default);
        let arg = self.prepare(arg, mode)?;
        args.insert(0, arg);
        let function = self
            .program
            .functions
            .get(&def)
            .cloned()
            .ok_or_else(|| Trap::new("E_UNRESOLVED_NAME", "adapter method body unavailable"))?;
        self.enter_env(env);
        let result = self.invoke_function(def, function, args);
        self.exit_env();
        self.temp_truncate(mark);
        result
    }
}

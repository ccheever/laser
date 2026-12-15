use crate::wait_eval as exact_core_eval;
use crate::wait_wire::*;
use crate::wait_eval::{Scope, Step, Trap};
use exact_core_route::Routes;
use exact_plan::{Plan, SlotsId, Value};
use exact_plan_observe as persist;
use std::rc::Rc;

pub fn paths(bytes: &[u8], names: &[String]) -> Result<Vec<String>, String> {
    let p = Plan::decode(bytes).map_err(|e| e.to_string())?;
    let (rows, pool) = code(&p);
    let resources = table(p.resources.iter().map(|row| p.str(row.name)));
    let mutations = table(p.mutations.iter().map(|row| p.str(row.name)));
    let mut indices = vec![0; p.slots.len()];
    let (n, _) = output(|dst| {
        k::ses_wait_paths(
            &strings(names),
            &derives(&p),
            &slots(&p),
            &resources,
            &mutations,
            &rows,
            &pool,
            &mut indices,
            dst,
        )
    })?;
    Ok(indices[..n as usize]
        .iter()
        .map(|&ix| p.str(p.slots[ix as usize].name).into())
        .collect())
}

struct ObservedScope {
    slots: Vec<Value>,
    derives: Vec<Option<Rc<[Step]>>>,
    routes: Option<Routes>,
}
impl Scope for ObservedScope {
    fn routes(&self) -> Option<&Routes> {
        self.routes.as_ref()
    }
    fn slot(&mut self, slot: SlotsId, pc: usize) -> Result<Value, Trap> {
        let id = k::ses_wait_scope(slot.0, width(self.slots.len()), false, false).unwrap();
        self.slots
            .get(id as usize)
            .cloned()
            .ok_or(Trap::Malformed { pc })
    }
    fn executable(&self, id: u32) -> Option<Rc<[Step]>> {
        let id = k::ses_wait_scope(id, width(self.derives.len()), false, false).unwrap();
        self.derives.get(id as usize).cloned().flatten()
    }
    fn cut(&self, region: Option<u32>) -> Option<u16> {
        k::ses_wait_scope(0, 0, true, region.is_some())
            .unwrap()
            .try_into()
            .ok()
    }
}

pub fn observed(
    bytes: &[u8],
    names: &[String],
    paths: &[String],
    values: &[String],
) -> Result<Vec<String>, String> {
    let mut p = Plan::decode(bytes).map_err(|e| e.to_string())?;
    let owned: Vec<_> = p
        .slots
        .iter()
        .map(|row| row.owner.is_some() as u8)
        .collect();
    let mut bindings = vec![0; owned.len()];
    let mut unsettled = vec![0; p.derives.len()];
    output(|dst| {
        k::ses_observed(
            &strings(paths),
            &slots(&p),
            &owned,
            width(values.len()),
            &mut bindings,
            &mut unsettled,
            dst,
        )
    })?;
    for (row, fresh) in p.derives.iter_mut().zip(unsettled) {
        row.unsettled = fresh != 0;
    }
    let mut slots = vec![];
    for (s, ix) in p.slots.iter().zip(bindings) {
        let v = match ix {
            u32::MAX => Value::Unit,
            i => persist::decode_observed(&p, s.ty, &values[i as usize], |_| {}).ok_or_else(
                || {
                    text(|dst| k::ses_wait_decode_error(paths[i as usize].as_bytes(), dst))
                        .unwrap_err()
                },
            )?,
        };
        slots.push(v);
    }
    let steps: Vec<_> = p
        .derives
        .iter()
        .map(|row| exact_core_eval::lower(p.code(row.body)).ok().map(Rc::from))
        .collect();
    let lowered: Vec<_> = steps.iter().map(|v| v.is_some() as u8).collect();
    let routes = p.router.is_some().then(|| Routes::new(&p)).transpose()?;
    let mut scope = ObservedScope {
        slots,
        derives: steps,
        routes,
    };
    let table = derives(&p);
    let mut results = vec![];
    for name in names {
        let (id, _) = output(|dst| k::ses_wait_execute(&table, name.as_bytes(), &lowered, dst))?;
        let steps = scope.executable(id).unwrap();
        let value = exact_core_eval::run(&steps, &p, &mut scope).map_err(|e| format!("{e:?}"))?;
        let kind = p.type_(p.derives[id as usize].ty).kind;
        output(|dst| {
            k::ses_wait_result(
                width(results.len()),
                kind as u32,
                matches!(value, Value::Bool(_)),
                dst,
            )
        })?;
        let mut json = String::new();
        exact_plan::value::untyped_json(&value, &mut json);
        results.push(json);
    }
    Ok(results)
}
#[cfg(test)]
#[path = "observed_tests.rs"]
mod tests;

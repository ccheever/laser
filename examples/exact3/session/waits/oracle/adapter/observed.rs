use crate::wait_eval as exact_core_eval;
use crate::wait_eval::{Scope, Step, Trap};
use crate::wait_wire::*;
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
    let mut scope = ObservedScope {
        slots: vec![],
        derives: vec![],
        routes: None,
    };
    let mut lowered = vec![];
    let table = derives(&p);
    let mut results = vec![];
    for step in 0.. {
        let request = k::ses_wait_next(
            step,
            &bindings,
            width(p.derives.len()),
            width(names.len()),
            p.router.is_some(),
        )
        .unwrap();
        let ix = request as u32 as usize;
        match request >> 32 {
            0 => return Ok(results),
            1 => scope.slots.push(Value::Unit),
            2 => {
                let ty = p.slots[scope.slots.len()].ty;
                let v = persist::decode_observed(&p, ty, &values[ix], |_| {}).ok_or_else(|| {
                    text(|dst| k::ses_wait_decode_error(paths[ix].as_bytes(), dst)).unwrap_err()
                })?;
                scope.slots.push(v);
            }
            3 => {
                let steps = exact_core_eval::lower(p.code(p.derives[ix].body))
                    .ok()
                    .map(Rc::from);
                lowered.push(steps.is_some() as u8);
                scope.derives.push(steps);
            }
            4 => scope.routes = Some(Routes::new(&p)?),
            5 => {
                let name = &names[ix];
                let (id, _) =
                    output(|dst| k::ses_wait_execute(&table, name.as_bytes(), &lowered, dst))?;
                let steps = scope.executable(id).unwrap();
                let value =
                    exact_core_eval::run(&steps, &p, &mut scope).map_err(|e| format!("{e:?}"))?;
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
                exact_core_eval::untyped(&value, &mut json);
                results.push(json);
            }
            _ => return Err("malformed wait request".into()),
        }
    }
    unreachable!()
}
#[cfg(test)]
#[path = "observed_tests.rs"]
mod tests;

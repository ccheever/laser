use crate::derives_k::*;

fn string(mut write: impl FnMut(&mut [u8]) -> Result<i64, LaserError>) -> String {
    let mut bytes = vec![0; 128];
    loop {
        let n = write(&mut bytes).unwrap();
        if n == -1 {
            bytes.resize(crate::leaf_updates::larger(bytes.len()).expect("K slice range exhausted"), 0);
            continue;
        }
        bytes.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(bytes).unwrap();
    }
}
fn resource_field(plan: &Plan, op: Opcode, id: u32) -> String {
    let paged =
        op == Opcode::LoadResource && plan.pagination(exact_plan::ResourcesId(id)).is_some();
    string(|dst| web_derives_resource(op as u32, id, paged, dst))
}
fn words(ops: impl IntoIterator<Item = Instruction>) -> Vec<u64> {
    ops.into_iter()
        .flat_map(|i| {
            let arg = if i.op == Opcode::Number {
                i.number.to_bits()
            } else {
                i.args[0]
            };
            let check = if i.op == Opcode::Call {
                match exact_plan::Stdlib::from_wire(arg as u8).map(crate::expr::call_check) {
                    None | Some(crate::expr::CallCheck::Total) => 0,
                    Some(crate::expr::CallCheck::ListWork) => 2,
                    _ => 1,
                }
            } else {
                0
            };
            [i.op as u64, arg, check]
        })
        .collect()
}
fn raw(plan: &Plan, body: Code) -> Vec<u64> {
    words(instructions(plan.code(body)).map(Result::unwrap))
}
fn check(plan: &Plan, body: Code, mode: u32, flags: u32) -> bool {
    let ops = words(crate::active::walk(plan, vec![body]));
    let lower = if mode == 4 {
        0
    } else {
        match crate::lowering::lower(plan, body) {
            Err(_) => 16,
            Ok(s) => {
                32 * (!s.checks.is_empty()) as u32 + 64 * s.value.finite_by_construction() as u32
            }
        }
    };
    web_derives_checks(mode, flags | lower, &ops).unwrap() == 1
}
fn check_read(plan: &Plan, id: u32) -> bool {
    let d = &plan.derives[id as usize];
    let f = d.owner.is_some() as u32
        + 2 * d.unsettled as u32
        + 4 * crate::active::numeric(plan, d.ty) as u32
        + 8 * crate::resource::guarded(plan, Some(d.body)) as u32;
    check(plan, d.body, 0, f)
}
fn projected(ops: &[Instruction], value: String) -> String {
    let rows = ops
        .iter()
        .flat_map(|i| [i.op as u32, i.args[0] as u32])
        .collect::<Vec<_>>();
    string(|dst| web_derives_project(value.as_bytes(), &rows, dst))
}
pub(crate) fn call(plan: &Plan, id: u32, scope: &Scope) -> Result<String, String> {
    let d = &plan.derives[id as usize];
    if let Some(p) = page_derive(plan, id as usize) {
        return Ok(string(|b| {
            web_derives_call(id, 16, p.resource as u32, p.field as u32, &[], b)
        }));
    }
    let owner = scope.owner(plan, d.owner)?;
    let joined = d.owner.is_some() && crate::routes::joined(plan);
    let indexed = joined && crate::expr::indexed(plan);
    let lit = plan
        .facts
        .tx_constant_derives
        .get(&id)
        .filter(|_| d.owner.is_none());
    let flags = d.owner.is_some() as u32
        + 2 * joined as u32
        + 4 * indexed as u32
        + 8 * lit.is_some() as u32;
    let values = |s: &Scope| {
        if d.owner.is_some() && !joined {
            s.values(plan).join(",")
        } else {
            String::new()
        }
    };
    let args = values(&owner);
    if !plan.facts.derive_functions.borrow().contains_key(&id) {
        let def = if let Some(lit) = lit {
            string(|b| web_derives_definition(id, flags, &[], lit.as_bytes(), &[], &[], &[], b))
        } else {
            let mut declared = d.owner.map(|a| Scope::at_arm(plan, a)).unwrap_or_default();
            declared.turns = true;
            declared.page = d.owner.is_none() && !plan.resource_pages.is_empty();
            declared.ordered = string_checks(plan, d.body)
                || instructions(plan.code(d.body)).any(|i| {
                    i.is_ok_and(|i| {
                        i.op == Opcode::LoadDerive && lazy_input(plan, i.args[0] as u32)
                    })
                });
            let body = crate::expr::lower(plan, d.body, &declared)?;
            let capture = crate::expr::capture_thunk(plan, d);
            let trivial = (plan.facts.tx_split || plan.facts.release_single_session)
                && !plan.facts.development
                && !d.unsettled
                && !capture
                && web_derives_checks(3, 0, &raw(plan, d.body)).unwrap() == 1;
            let params = values(&declared);
            let guard = !trivial && !capture && crate::resource::guarded(plan, None);
            let quoted = if guard {
                crate::resource::quote(plan.str(d.name))
            } else {
                String::new()
            };
            let mut deps = String::new();
            let mut locals = vec![];
            if !trivial {
                deps = crate::shapes::inputs(plan, &declared, inputs(plan, d.body, &declared)?);
                for slot in crate::active::access(plan, d.body, Opcode::LoadSlot) {
                    if plan.slots[slot as usize].owner.is_some() {
                        if let Ok(i) = slots(plan).binary_search(&slot) {
                            locals.push(i as u32);
                        }
                    }
                }
            }
            let flags = flags
                + 16 * trivial as u32
                + 32 * guard as u32
                + 64 * plan.facts.development as u32;
            string(|b| {
                web_derives_definition(
                    id,
                    flags,
                    params.as_bytes(),
                    body.as_bytes(),
                    quoted.as_bytes(),
                    deps.as_bytes(),
                    &locals,
                    b,
                )
            })
        };
        plan.facts.derive_functions.borrow_mut().insert(id, def);
    }
    Ok(string(|b| {
        web_derives_call(id, flags, owner.shift(), 0, args.as_bytes(), b)
    }))
}
pub(crate) fn validation(plan: &Plan) -> Result<(String, String, String), String> {
    let mut rows = vec![];
    let mut edges = vec![];
    let mut text = String::new();
    for (rank, id) in exact_core_engine::derive_evaluation_order(plan)?
        .into_iter()
        .enumerate()
    {
        let d = &plan.derives[id];
        let mut kind = 0;
        if d.owner.is_none() && !d.unsettled {
            if indexed_range(plan, d) {
                let initial = range_may_refuse(plan, d.body, std::iter::empty());
                let deps = dependencies(plan, d.body);
                let edits = deps
                    .intersection(crate::active::writable(plan))
                    .copied()
                    .collect::<Vec<_>>();
                if initial || !edits.is_empty() {
                    kind = if initial { 3 } else { 2 };
                    crate::expr::Helper::RangeLimit.require(plan);
                }
                let start = text.len();
                if kind != 0 {
                    text += &call(plan, id as u32, &Scope::default())?;
                }
                rows.extend([id as u32, kind, start as u32, (text.len() - start) as u32]);
                for slot in edits {
                    let index = slots(plan)
                        .binary_search(&slot)
                        .map_err(|_| "derive slot")?;
                    edges.extend([index as u32, rank as u32]);
                }
                continue;
            } else if validates(plan, id as u32) {
                if standalone(plan) && range_may_refuse(plan, d.body, action_bodies(plan)) {
                    crate::expr::Helper::RangeLimit.require(plan);
                }
                kind = 1;
            }
        }
        let start = text.len();
        if kind != 0 {
            text += &call(plan, id as u32, &Scope::default())?;
        }
        rows.extend([id as u32, kind, start as u32, (text.len() - start) as u32]);
    }
    let part = |mode| {
        string(|b| {
            web_derives_validation(
                mode,
                plan.facts.development,
                &rows,
                &edges,
                text.as_bytes(),
                b,
            )
        })
    };
    Ok((part(0), part(1), part(2)))
}
fn range_may_refuse(plan: &Plan, body: Code, actions: impl Iterator<Item = Code>) -> bool {
    let ops = words(crate::active::walk(plan, vec![body]));
    match web_derives_range(&ops).unwrap() {
        -1 => false,
        -2 => true,
        id => {
            let init = raw(plan, plan.slots[usize::try_from(id).unwrap()].init);
            let mut writes = vec![];
            for action in actions {
                writes.extend(raw(plan, action));
                writes.extend([61, 0, 0]);
            }
            !web_derives_bounded(id as u32, &init, &writes).unwrap()
        }
    }
}

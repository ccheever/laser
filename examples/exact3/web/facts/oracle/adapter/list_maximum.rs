//! Length admission for the browser's list and positional record values.
//! Adapter: every decision and every byte written is facts/list_maximum.lsrk
//! (reachability of declared maxima over the type graph, the runtime
//! helper, limits, typed writes, admissions, visits and the diagnostic).
//! Rust lays out the type, field and slot rows, passes what other owners
//! decide (the resource owner's extended flag, the expression owner's
//! finite helper) and records K's demand for the runtime helper in the
//! plan's facts.
use crate::facts_k::{traced, write as grow};
use crate::plan::Plan;
use exact_plan::{TypeKind, TypesId};

pub(crate) enum Carrier {
    Transaction,
    Resource,
    Route,
    ScalarRegion,
}

/// R9: a build with FACTS_BYPASS naming an entry skips K there and returns
/// the empty answer; the linked check requires the suites to fail.
fn bypass(entry: &str) -> bool {
    option_env!("FACTS_BYPASS") == Some(entry)
}

/// list_maximum.lsrk layouts: type rows (kind, element or NONE, first
/// field, field count, maximum or zero), field rows (type, name span) and
/// the name bytes.
struct Tables {
    types: Vec<u32>,
    fields: Vec<u32>,
    text: Vec<u8>,
}

fn tables(plan: &exact_plan::Plan) -> Tables {
    let mut t = Tables {
        types: Vec::with_capacity(plan.types.len() * 5),
        fields: Vec::with_capacity(plan.fields.len() * 3),
        text: Vec::new(),
    };
    for (i, row) in plan.types.iter().enumerate() {
        let kind = match row.kind {
            TypeKind::List => 1,
            TypeKind::Option => 2,
            TypeKind::Record => 3,
            _ => 0,
        };
        t.types.extend([
            kind,
            row.elem.map_or(u32::MAX, |id| id.0),
            row.fields.start,
            row.fields.len,
            plan.list_maximum(TypesId(i as u32)).map_or(0, |m| m.get()),
        ]);
    }
    for f in plan.fields.iter() {
        let name = plan.str(f.name).as_bytes();
        t.fields.extend([f.ty.0, t.text.len() as u32, name.len() as u32]);
        t.text.extend_from_slice(name);
    }
    t
}

fn slot_types(plan: &Plan) -> Vec<u32> {
    plan.slots.iter().map(|s| s.ty.0).collect()
}

pub(crate) fn runtime(plan: &Plan, development: bool, carrier: Carrier) -> String {
    if bypass("runtime") {
        return String::new();
    }
    let asked = plan.facts.list_maximum.get();
    // The resource owner decides `extended`; only the Resource carrier reads it.
    let (carrier, extended) = match carrier {
        Carrier::Transaction => (0, false),
        Carrier::Resource => (1, asked && crate::resource::sources::extended(plan)),
        Carrier::Route => (2, false),
        Carrier::ScalarRegion => (3, false),
    };
    let t = tables(plan);
    let slots = slot_types(plan);
    grow("web_list_runtime", |dst| {
        web_facts_k::web_list_runtime(&t.types, &t.fields, &slots, asked, development, extended, carrier, dst)
    })
}

pub(crate) fn route_helpers(plan: &Plan, script: &mut String) {
    if bypass("helpers") {
        return;
    }
    let t = tables(plan);
    let slots = slot_types(plan);
    let asked = plan.facts.list_maximum.get();
    let finite = crate::expr::finite_helper(plan);
    script.push_str(&grow("web_list_route_helpers", |dst| {
        web_facts_k::web_list_route_helpers(&t.types, &t.fields, &slots, asked, finite.as_bytes(), dst)
    }));
}

/// Modes of web_list_maximum: 0 limit, 1 named limit, 2 typed write,
/// 3 admission, 4 diagnostic.
fn maximum(plan: &exact_plan::Plan, mode: u32, ty: TypesId, value: &str, path: &str) -> (String, bool) {
    let t = tables(plan);
    let mut demand = [0u8; 1];
    let out = grow("web_list_maximum", |dst| {
        demand[0] = 0;
        web_facts_k::web_list_maximum(
            mode,
            ty.0,
            &t.types,
            &t.fields,
            &t.text,
            value.as_bytes(),
            path.as_bytes(),
            &mut demand,
            dst,
        )
    });
    (out, demand[0] != 0)
}

fn demanded(plan: &Plan, (out, demand): (String, bool)) -> String {
    if demand {
        plan.facts.list_maximum.set(true);
    }
    out
}

pub(crate) fn limit(plan: &Plan, ty: TypesId, value: &str, path: Option<&str>) -> String {
    if bypass("maximum") {
        return value.into();
    }
    match path {
        Some(path) => demanded(plan, maximum(plan, 1, ty, value, path)),
        None => demanded(plan, maximum(plan, 0, ty, value, "")),
    }
}

pub(crate) fn contains(plan: &Plan, ty: TypesId) -> bool {
    if bypass("contains") {
        return false;
    }
    let t = tables(plan);
    traced("web_list_contains");
    web_facts_k::web_list_contains(&t.types, &t.fields, ty.0)
        .unwrap_or_else(|e| panic!("facts K web_list_contains trapped: {e:?}"))
}

pub(crate) fn admit(plan: &Plan, ty: TypesId, value: String, path: &str) -> String {
    if bypass("maximum") {
        return value;
    }
    demanded(plan, maximum(plan, 3, ty, &value, path))
}

pub(crate) fn write(plan: &Plan, ty: TypesId, value: String, path: &str) -> String {
    if bypass("maximum") {
        return value;
    }
    demanded(plan, maximum(plan, 2, ty, &value, path))
}

pub(crate) fn without_carrier(plan: &exact_plan::Plan, ty: TypesId, name: &str, reason: &str) -> String {
    if bypass("maximum") {
        return reason.into();
    }
    // The diagnostic never asks for the runtime helper.
    maximum(plan, 4, ty, reason, name).0
}

pub(crate) fn visit(plan: &Plan, slots: &[u32], excluded: &[usize]) -> String {
    if bypass("visit") {
        return String::new();
    }
    let mut t = tables(plan);
    let mut rows = Vec::with_capacity(slots.len() * 3);
    for &slot in slots {
        let row = &plan.slots[slot as usize];
        let name = plan.str(row.name).as_bytes();
        rows.extend([row.ty.0, t.text.len() as u32, name.len() as u32]);
        t.text.extend_from_slice(name);
    }
    let excluded: Vec<u32> = excluded.iter().map(|&i| i as u32).collect();
    let mut demand = [0u8; 1];
    let out = grow("web_list_visit", |dst| {
        demand[0] = 0;
        web_facts_k::web_list_visit(&t.types, &t.fields, &rows, &excluded, &t.text, &mut demand, dst)
    });
    demanded(plan, (out, demand[0] != 0))
}

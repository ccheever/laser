use crate::{
    plan::Plan,
    plan_view::{code, pack},
    resources_abi::*,
};
use exact_plan::Code;

// All four queries use the lead's Code tables. Scratch contents are
// unpublished on -1. No offsets survive a change of plan generation.
pub(crate) fn walk(
    plan: &Plan,
    query: u32,
    roots: impl IntoIterator<Item = Code>,
    seeds: &[u32],
) -> Vec<u64> {
    let c = code(plan);
    let roots: Vec<_> = roots.into_iter().map(pack).collect();
    let mut ends = vec![0; plan.resources.len()];
    let mut spans = vec![0; roots.len() + c.args.len() + 2 * plan.resources.len()];
    let mut stack = vec![0; roots.len() + seeds.len() + 16];
    let mut dst = vec![0; 64];
    loop {
        let n = web_resource_walk(
            query,
            c.router,
            &plan.code,
            &roots,
            &c.derives,
            &c.args,
            &c.pages,
            &c.resources,
            &c.init,
            seeds,
            &mut spans,
            &mut ends,
            &mut stack,
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            grow(&mut spans);
            grow(&mut stack);
            grow(&mut dst);
            continue;
        }
        dst.truncate(n.try_into().expect("invalid resource closure"));
        return dst;
    }
}

fn ids(words: Vec<u64>) -> Vec<u32> {
    words.into_iter().map(|v| v.try_into().unwrap()).collect()
}

pub(crate) fn writable(plan: &Plan) -> Vec<u32> {
    let actions = plan
        .view_handlers()
        .map(|h| h.action)
        .chain(plan.component_use_actions.iter().map(|a| a.target))
        .chain(plan.facts.replies.actions());
    ids(walk(plan, 1, actions.map(|id| plan.action(id).body), &[]))
}

pub(crate) fn reached(plan: &Plan) -> Vec<u32> {
    let timers = plan.timers.iter().map(|t| plan.action(t.action).body);
    let mut seeds = writable(plan);
    seeds.extend(ids(walk(plan, 1, timers, &[])));
    seeds.extend(plan.mutations.iter().map(|m| m.slot.0));
    seeds.extend(
        plan.component_def_frames
            .iter()
            .flat_map(|f| f.slots.iter().map(|s| s.0)),
    );

    let mut roots: Vec<_> = plan
        .view_bindings()
        .filter(|b| !crate::projection::props::inert_binding(b))
        .map(|b| b.expr)
        .collect();
    roots.extend(plan.regions.iter().flat_map(|r| [r.subject, r.key]));
    roots.extend(plan.facts.replies.actions().map(|id| plan.action(id).body));
    roots.extend(
        plan.component_uses
            .iter()
            .flat_map(|u| u.args.iter().map(|a| plan.arg(a).expr)),
    );
    for a in plan.component_use_actions.iter() {
        roots.push(plan.action(a.target).body);
        roots.extend(a.curried.iter().map(|id| plan.arg(id).expr));
    }
    roots.extend(
        plan.view_nodes()
            .flat_map(|(_, n)| crate::drawing::codes(plan, &n)),
    );
    roots.extend(
        plan.derives
            .iter()
            .filter(|d| d.owner.is_none())
            .map(|d| d.body),
    );
    for h in plan.view_handlers() {
        roots.push(plan.action(h.action).body);
        roots.extend(h.args.iter().map(|id| plan.arg(id).expr));
    }
    roots.extend(
        plan.timers
            .iter()
            .flat_map(|t| [t.gate, t.key, plan.action(t.action).body]),
    );
    roots.extend(plan.route_guards.iter().map(|g| g.predicate));
    ids(walk(plan, 2, roots, &seeds))
}

pub(crate) fn changing(plan: &Plan) -> bool {
    let roots = plan
        .regions
        .iter()
        .filter(|r| plan.baked_path(r.parent, r.arm))
        .flat_map(|r| [r.subject, r.key]);
    let reads = ids(walk(plan, 3, roots, &[]));
    let fixed: Vec<_> = reads
        .iter()
        .copied()
        .filter(|&id| crate::bindings::fixed_slot(plan, id))
        .collect();
    web_resource_changing(plan.router.map_or(0, |id| id.0 + 1), &reads, &fixed).unwrap()
}

fn grow(words: &mut Vec<u64>) {
    let next = words.len().max(1).saturating_mul(2).min(u32::MAX as usize);
    assert!(
        next > words.len(),
        "resource closure exceeds ABI index range"
    );
    words.resize(next, 0);
}

extern crate event_bindings as k;
use super::{binding, literal};
use crate::plan::Plan;
use exact_kernel_style::PropId;
use exact_plan::NodesId;
use std::collections::BTreeSet;

pub(crate) fn uses_ink(plan: &Plan, site: usize) -> bool {
    let node = plan.node(NodesId(site as u32));
    let ids: Vec<_> = node
        .bindings
        .iter()
        .map(|id| {
            let b = plan.binding(id);
            ((b.kind as u32) << 16) | b.id as u32
        })
        .collect();
    if !k::web_events_ink(&ids).unwrap() {
        return false;
    }
    let (mut parent, mut arm) = (node.parent, node.arm);
    let mut style = None;
    loop {
        let request = k::web_events_ancestor(
            parent.map_or(u32::MAX, |id| id.0),
            arm.map_or(u32::MAX, |id| id.0),
            style.as_deref().unwrap_or("").as_bytes(),
        )
        .unwrap();
        match request >> 32 {
            0 => return request != 0,
            1 => {
                let id = NodesId(request as u32);
                style = literal(plan, id.0 as usize, PropId::ListStyle);
                let ancestor = plan.node(id);
                (parent, arm) = (ancestor.parent, ancestor.arm);
            }
            2 => {
                style = None;
                let region = plan.region(plan.arm(exact_plan::ArmsId(request as u32)).region);
                (parent, arm) = (region.parent, region.arm);
            }
            _ => unreachable!(),
        }
    }
}

pub(crate) fn live(
    plan: &Plan,
    runner: &exact_core_engine::DevStyleSnapshot,
) -> (bool, BTreeSet<NodesId>) {
    let keys = plan
        .bindings
        .iter()
        .map(|b| ((b.kind as u32) << 16) | u32::from(b.id))
        .collect::<Vec<_>>();
    if !k::web_events_destructive(&keys).unwrap() {
        return (false, Default::default());
    }
    let router = plan.router.map_or(u32::MAX, |id| id.0);
    let mut step = 0;
    let mut blocked = false;
    let mut selected = Plan::new(plan);
    let snapshot = loop {
        step = k::web_events_route_request(
            plan.facts.development as u32,
            plan.router.is_some() as u32,
            step,
            blocked as u32,
        )
        .unwrap();
        blocked = match step {
            0 => break Default::default(),
            1 => crate::routes::input(plan),
            2 => crate::routes::joined(plan),
            3 => crate::active::writable(plan).contains(&router),
            4 => crate::active::walk(
                plan,
                plan.timers
                    .iter()
                    .map(|t| plan.action(t.action).body)
                    .chain(
                        plan.mutations
                            .iter()
                            .filter_map(|m| m.then.map(|a| plan.action(a).body)),
                    )
                    .collect(),
            )
            .iter()
            .any(|op| k::web_events_store(op.op as u32, op.args[0], router).unwrap()),
            5 => break crate::regions::selection(plan, runner),
            _ => unreachable!(),
        };
    };
    let base: Vec<_> = snapshot
        .into_iter()
        .flat_map(|(id, arm)| [id, u32::try_from(arm).unwrap()])
        .collect();
    let mut answers = vec![0; plan.regions.len()];
    for (i, r) in plan.regions.iter().enumerate() {
        if k::web_events_when(r.kind as u32, 0).unwrap() == 2 {
            let scope = super::site_scope(&selected, r.parent, r.arm);
            answers[i] = match crate::expr::constant(&selected, r.subject, &scope) {
                Some(exact_plan::Value::Bool(b)) => 1 + b as u8,
                _ => 3,
            };
        }
    }
    let mut pairs = vec![0; base.len() + 2 * answers.len()];
    let n = usize::try_from(k::web_events_overlay(&base, &answers, &mut pairs).unwrap()).unwrap();
    selected.facts.route_arms = Some(
        pairs[..n]
            .chunks_exact(2)
            .map(|r| (r[0], r[1] as usize))
            .collect(),
    );
    let plan = &selected;
    let mut answers = vec![0; plan.nodes.len()];
    let mut ink = 0;
    for (site, node) in plan.nodes.iter().enumerate() {
        let Some(b) = binding(plan, site, PropId::Destructive) else {
            continue;
        };
        let mut answer = 1 + crate::regions::included(plan, node.parent, node.arm) as u32;
        loop {
            match k::web_events_ink_step(ink, answer).unwrap() {
                3 => answer = if uses_ink(plan, site) { 3 } else { 0 },
                4 => {
                    answer = match crate::expr::constant(
                        plan,
                        b.expr,
                        &super::site_scope(plan, node.parent, node.arm),
                    ) {
                        Some(exact_plan::Value::Bool(false)) => 4,
                        _ => 5,
                    }
                }
                2 => break,
                value => {
                    ink = value;
                    break;
                }
            }
        }
        answers[site] = answer as u8;
    }
    let mut ids = vec![0; answers.len()];
    let result = k::web_events_ink_finish(&answers, &mut ids).unwrap();
    assert!(result >= 0);
    (
        result & 1 != 0,
        ids.into_iter()
            .take((result >> 1) as usize)
            .map(NodesId)
            .collect(),
    )
}
pub(crate) fn stylesheet(scheme: Option<&str>) -> String {
    k::text(|dst| {
        k::web_events_stylesheet(
            scheme.is_some() as u32,
            scheme.unwrap_or("").as_bytes(),
            dst,
        )
    })
}

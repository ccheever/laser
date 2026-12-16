extern crate event_bindings as k;
use super::literal;
use crate::event_view::{view, View, NONE};
use crate::plan::Plan;
use exact_kernel_style::PropId;
use exact_plan::NodesId;
use std::collections::BTreeSet;

pub(crate) fn uses_ink(plan: &Plan, site: usize) -> bool {
    resolve_ink(plan, &view(plan), site as u32)
}

fn resolve_ink(plan: &Plan, v: &View, mut site: u32) -> bool {
    let mut answer: Option<String> = None;
    loop {
        let request = k::web_events_ink_view(
            &v.nodes,
            &v.regions,
            &v.arms,
            &v.bindings,
            &v.strs,
            &plan.code,
            &v.text,
            site,
            PropId::ListStyle as u32,
            answer.is_some() as u32,
            answer.as_deref().unwrap_or("").as_bytes(),
        )
        .unwrap();
        match request {
            0 | 1 => return request != 0,
            _ => {
                site = (request - 2).try_into().expect("invalid ink ancestry");
                answer = Some(literal(plan, site as usize, PropId::ListStyle).unwrap_or_default());
            }
        }
    }
}

pub(crate) fn live(
    plan: &Plan,
    runner: &exact_core_engine::DevStyleSnapshot,
) -> (bool, BTreeSet<NodesId>) {
    let v = view(plan);
    let mut targets = vec![NONE; plan.nodes.len()];
    if k::web_events_ink_targets(&v.nodes, &v.bindings, &mut targets).unwrap() == 0 {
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
            4 => {
                crate::commands::walk_query(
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
                    5,
                    "",
                )
                .0 != 0
            }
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
        if targets[site] == NONE {
            continue;
        }
        let b = plan.binding(exact_plan::BindingsId(targets[site]));
        let mut answer = 1 + crate::regions::included(plan, node.parent, node.arm) as u32;
        loop {
            match k::web_events_ink_step(ink, answer).unwrap() {
                3 => {
                    answer = if resolve_ink(plan, &v, site as u32) {
                        3
                    } else {
                        0
                    }
                }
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

extern crate event_bindings as k;
use super::{binding, literal};
use crate::plan::Plan;
use exact_kernel_style::PropId;
use exact_plan::{BindingKind, NodesId};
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
    loop {
        if let Some(id) = parent {
            if literal(plan, id.0 as usize, PropId::ListStyle)
                .is_some_and(|style| k::web_events_grouped(style.as_bytes()).unwrap())
            {
                return false;
            }
            let ancestor = plan.node(id);
            (parent, arm) = (ancestor.parent, ancestor.arm);
        } else if let Some(id) = arm {
            let region = plan.region(plan.arm(id).region);
            (parent, arm) = (region.parent, region.arm);
        } else {
            return true;
        }
    }
}

pub(crate) fn live(
    plan: &Plan,
    runner: &exact_core_engine::DevStyleSnapshot,
) -> (bool, BTreeSet<NodesId>) {
    if !plan.bindings.iter().any(|binding| {
        binding.kind == BindingKind::Prop && binding.id == PropId::Destructive as u16
    }) {
        return (false, BTreeSet::new());
    }
    let fixed_route = plan.router.is_some_and(|router| {
        k::web_events_fixed(
            plan.facts.development as u32,
            1,
            crate::routes::input(plan) as u32,
            crate::routes::joined(plan) as u32,
            crate::active::writable(plan).contains(&router.0) as u32,
            crate::active::walk(
                plan,
                plan.timers
                    .iter()
                    .map(|timer| plan.action(timer.action).body)
                    .chain(plan.mutations.iter().filter_map(|mutation| {
                        mutation.then.map(|action| plan.action(action).body)
                    }))
                    .collect(),
            )
            .iter()
            .any(|op| op.op == exact_plan::Opcode::StoreSlot && op.args[0] == u64::from(router.0))
                as u32,
        )
        .unwrap()
    });
    let mut selected = Plan::new(plan);
    let mut arms = if fixed_route {
        crate::regions::selection(plan, runner)
    } else {
        Default::default()
    };
    for (id, region) in plan.regions.iter().enumerate() {
        if region.kind == exact_plan::RegionKind::When {
            let scope = super::site_scope(&selected, region.parent, region.arm);
            if let Some(exact_plan::Value::Bool(value)) =
                crate::expr::constant(&selected, region.subject, &scope)
            {
                arms.insert(id as u32, usize::from(!value));
            }
        }
    }
    selected.facts.route_arms = Some(arms);
    let plan = &selected;
    let mut ink = false;
    let mut unreachable = BTreeSet::new();
    for (site, node) in plan.nodes.iter().enumerate() {
        let Some(binding) = binding(plan, site, PropId::Destructive) else {
            continue;
        };
        let included = crate::regions::included(plan, node.parent, node.arm);
        let neutral = included && !ink && uses_ink(plan, site);
        let negative = neutral
            && matches!(
                crate::expr::constant(
                    plan,
                    binding.expr,
                    &super::site_scope(plan, node.parent, node.arm)
                ),
                Some(exact_plan::Value::Bool(false))
            );
        match k::web_events_live(included as u32, ink as u32, neutral as u32, negative as u32)
            .unwrap()
        {
            2 => {
                unreachable.insert(NodesId(site as u32));
            }
            value => ink = value != 0,
        }
    }
    (ink, unreachable)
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

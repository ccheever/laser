// Marshal the immutable tables consumed by the facts group's K visitor.
// The graph remains local to visit_writes. Apply each returned request
// before advancing to the next so that graph failures retain their order.
use super::Graph;
use crate::{derives_k as k, plan::Plan};
use exact_plan::{EventKind, NodesId, NodesRow};

fn event_tables(raw: &exact_plan::Plan) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let mut events = Vec::new();
    for kind in EventKind::ALL.iter() {
        match crate::events::disposition(*kind) {
            crate::events::Disposition::Lowered(row) => events.extend([1, row.carried as u32]),
            _ => events.extend([0, 0]),
        }
    }
    let handlers = raw
        .handlers
        .iter()
        .flat_map(|h| [h.event as u32, h.action.0, h.args.len])
        .collect();
    let actions = raw.actions.iter().map(|a| a.params.len).collect();
    (events, handlers, actions)
}
pub(super) fn control(node: &NodesRow) -> bool {
    k::web_address_control(node.node_type as u32).unwrap()
}
pub(super) fn has_credential_events(raw: &exact_plan::Plan) -> bool {
    let (events, handlers, actions) = event_tables(raw);
    k::web_address_credential_events(&handlers, &actions, &events).unwrap()
}

pub(super) struct Tables {
    handlers: Vec<u32>,
    actions: Vec<u32>,
    events: Vec<u32>,
    nodes: Vec<u32>,
    arms: Vec<u32>,
    regions: Vec<u32>,
    inputs: Vec<u32>,
}
impl Tables {
    pub(super) fn new(plan: &Plan) -> Self {
        let (events, handlers, actions) = event_tables(plan);
        let mut nodes = Vec::new();
        for n in plan.nodes.iter() {
            nodes.extend([
                n.parent.map_or(u32::MAX, |v| v.0),
                n.arm.map_or(u32::MAX, |v| v.0),
                n.node_type as u32,
                n.bindings.start,
                n.bindings.len,
                n.handlers.start,
                n.handlers.len,
                0,
                u32::MAX,
            ]);
        }
        Self {
            handlers,
            actions,
            events,
            nodes,
            arms: plan.arms.iter().map(|a| a.region.0).collect(),
            regions: plan
                .regions
                .iter()
                .flat_map(|r| {
                    [
                        r.parent.map_or(u32::MAX, |v| v.0),
                        r.arm.map_or(u32::MAX, |v| v.0),
                        r.arms.start,
                    ]
                })
                .collect(),
            inputs: plan.facts.route_inputs.iter().map(|&i| i as u32).collect(),
        }
    }
    pub(super) fn seeds(&self, fields: Vec<usize>) -> Vec<u32> {
        let ids = fields.into_iter().map(|i| i as u32).collect::<Vec<_>>();
        let mut dst = vec![0; 64];
        loop {
            let n = k::web_address_seeds(
                &ids,
                &self.nodes,
                &self.arms,
                &self.regions,
                &self.handlers,
                &self.actions,
                &self.inputs,
                &mut dst,
            )
            .unwrap();
            if n == -1 {
                dst.resize(dst.len().checked_mul(2).unwrap(), 0);
                continue;
            }
            dst.truncate(n.try_into().unwrap());
            return dst;
        }
    }
    pub(super) fn attach(&mut self, graph: &mut Graph, plan: &Plan) -> Result<(), String> {
        for (i, n) in plan.nodes.iter().enumerate() {
            let id = NodesId(i as u32);
            self.nodes[9 * i + 7] =
                crate::list_window::pitch(plan, id).is_some_and(|w| w.scroll) as u32;
            self.nodes[9 * i + 8] = plan
                .regions_at(Some(id), n.arm)
                .next()
                .map_or(u32::MAX, |(r, _)| r as u32);
        }
        let mut bindings = vec![];
        for id in 0..plan.bindings.len() {
            let b = plan.binding(exact_plan::BindingsId(id as u32));
            bindings.extend([
                (b.kind != exact_plan::BindingKind::Prop) as u32,
                b.id as u32,
                b.expr.offset,
                b.expr.len,
            ]);
        }
        let mut text = vec![];
        let mut strs = vec![];
        for s in plan.strings.iter() {
            strs.extend([text.len() as u32, s.len() as u32]);
            text.extend_from_slice(s.as_bytes());
        }
        let mut select = vec![0; plan.nodes.len()];
        let mut dst = vec![0; 80];
        loop {
            let n = k::web_address_attach(
                &self.nodes,
                &self.arms,
                &self.regions,
                &bindings,
                &self.handlers,
                &self.actions,
                &self.events,
                &self.inputs,
                &strs,
                &plan.code,
                &text,
                &mut select,
                &mut dst,
            )
            .unwrap();
            if n == -1 {
                dst.resize(dst.len().checked_mul(2).unwrap(), 0);
                continue;
            }
            if n == -2 {
                return Err("a windowed scroll record needs its keyed list".into());
            }
            dst.truncate(n.try_into().unwrap());
            break;
        }
        for row in dst.chunks_exact(5) {
            let (code, scope) = if row[0] == 1 {
                let region = plan.region(exact_plan::RegionsId(row[2]));
                (region.key, graph.scope(region.arms.iter().next()))
            } else {
                let node = plan.node(NodesId(row[1]));
                (
                    plan.binding(exact_plan::BindingsId(row[2])).expr,
                    graph.site_scope(plan, node.parent, node.arm),
                )
            };
            let value = graph.code(plan, code, 0, scope, None)?;
            graph.edge(
                value,
                graph.actions[row[3] as usize].params + row[4] as usize,
            );
        }
        Ok(())
    }
}

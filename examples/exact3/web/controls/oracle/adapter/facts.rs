use super::{intern, k, textarea, written, ColdControls, Hooks};
use crate::plan::Plan;
use exact_kernel_style::NodeType;
use exact_plan::EventKind::{Change, Input};

pub(super) fn unconditional(plan: &Plan, node: &exact_plan::NodesRow) -> bool {
    // Follow only the row K requests. The list window belongs to the
    // supplied row. No whole-plan allocation is needed for this walk.
    let mut parent = node.parent;
    let mut arm = node.arm;
    let mut window = crate::list_window::contains_node(plan, node) as u8;
    for _ in 0..=plan.nodes.len() {
        match k::web_control_ancestor(parent.map_or(0, |id| id.0 + 1), arm.is_some() as u8, window)
            .unwrap()
        {
            -1 => return false,
            0 => return true,
            next => {
                let row = plan.node(exact_plan::NodesId((next - 1) as u32));
                parent = row.parent;
                arm = row.arm;
                window = 0;
            }
        }
    }
    false
}

pub(super) fn listened(plan: &Plan, node: &exact_plan::NodesRow) -> bool {
    let events = node
        .handlers
        .iter()
        .map(|id| {
            let event = plan.handler(id).event;
            u8::from(event == Input)
                | u8::from(event == Change) << 1
                | u8::from(plan.facts.route_inputs.contains(&(id.0 as usize))) << 2
        })
        .collect::<Vec<_>>();
    k::web_control_listened((node.node_type == NodeType::TextInput as u8) as u8, &events).unwrap()
}

pub(super) fn tested(tests: &[(bool, &str)], joiner: &str, then: &str) -> String {
    let mut rows = Vec::new();
    let mut data = Vec::new();
    for &(keep, s) in tests {
        rows.extend([keep as u32, s.len().try_into().unwrap()]);
        data.extend_from_slice(s.as_bytes());
    }
    written(|d| k::web_control_tested(&rows, &data, joiner.as_bytes(), then.as_bytes(), d))
}

impl ColdControls {
    pub(crate) fn cut(&mut self, plan: &Plan, facts: &Hooks) {
        let nodes = plan
            .nodes
            .iter()
            .map(|n| {
                let control = n.node_type == NodeType::Control as u8;
                let other = control
                    && crate::projection::nodes::plan_element(plan, &n)
                        .is_ok_and(|(tag, _)| tag != "input");
                u8::from(control) | u8::from(textarea(plan, &n)) << 1 | u8::from(other) << 2
            })
            .collect::<Vec<_>>();
        let mask = k::web_control_cut(facts.control_mask(), &nodes).unwrap();
        self.single = mask & 1 != 0;
        self.calendar = mask & 2 != 0;
        self.text_inputs = mask & 4 != 0;
        self.no_textarea = mask & 8 != 0;
    }
}
impl Hooks {
    pub(super) fn retires(&self) -> bool {
        self.control_bit(4)
    }
    pub(super) fn closed(&self) -> Option<&'static str> {
        let s = self.control_fragment(0, false);
        (!s.is_empty()).then(|| intern(s))
    }
    pub(super) fn blocked(&self) -> String {
        self.control_fragment(1, false)
    }
    pub(super) fn door(&self, only: bool) -> String {
        self.control_fragment(2, only)
    }
    pub(super) fn present_repair(&self, only: bool, pending: &str) -> String {
        written(|d| k::web_control_repair(self.control_mask(), only as u8, pending.as_bytes(), d))
    }
    pub(super) fn all_read(&self) -> bool {
        self.control_bit(16)
    }
    pub(super) fn return_order(&self) -> [&'static str; 3] {
        [4, 5, 6].map(|i| intern(self.control_fragment(i, false)))
    }
}

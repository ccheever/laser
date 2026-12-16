// A decoded plan may use one binding in several node ranges.
use exact_plan::{BindingKind, BindingsRow, Code, Plan};
pub fn plan(nodes: usize) -> Plan {
    let mut p = contract::compile("component App:\n  view:\n    text \"hi\"\n").unwrap();
    let mut node = p.nodes.iter().next().unwrap().clone();
    node.bindings.start = 0;
    node.bindings.len = 1;
    *p.nodes.to_mut() = vec![node; nodes];
    *p.code.to_mut() = vec![3, 40];
    *p.bindings.to_mut() = vec![BindingsRow {
        kind: BindingKind::Style,
        id: 92,
        expr: Code { offset: 0, len: 2 },
        written: true,
    }];
    let decoded = Plan::decode(&p.encode()).unwrap();
    decoded.validate_semantics().unwrap();
    decoded
}

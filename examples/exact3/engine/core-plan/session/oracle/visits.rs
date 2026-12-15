// Project the plan rows visited by the reference fixtures. The plan
// supplies the ranges and the public query supplies the early exit.
// Each hit comes from one binding or the enclosing conditional.
fn visible_path(trace: &str, p: &Plan, s: &Session, slot: SlotId, chain: &[u32], hit: bool, subject: bool) {
    use exact_plan::{ArmsId, NodesId, BindingKind};
    let site = s.node_site(slot).unwrap();
    let node = p.node(site);
    let code = site.0 as u64 + 1;
    let declaration = s.core().declaration(slot).map_or(0, |id| id as u64 + 1);
    let fixed = if declaration == 0 { code } else { 0 };
    record(trace, 54, "", &[], &[0, 0, fixed, declaration], 0, &[code]);
    let link = |parent: Option<NodesId>, arm: Option<ArmsId>| {
        [parent.map_or(0, |i| i.0 as u64 + 1), arm.map_or(0, |i| i.0 as u64 + 1)]
    };
    let mut path = Vec::new();
    let mut depth = chain.len();
    let mut start = [0; 10];
    start[1] = node.bindings.start as u64;
    start[2] = depth as u64;
    start[3] = node.bindings.len as u64;
    start[4..6].copy_from_slice(&link(node.parent, node.arm));
    path.push((start, false));
    for (i, id) in node.bindings.iter().enumerate() {
        let binding = p.binding(id);
        let mut row = start;
        row[0] = 1;
        row[1] = id.0 as u64;
        row[3] -= i as u64;
        row[6..].copy_from_slice(&[binding.kind as u64, binding.id as u64,
            BindingKind::Prop as u64, exact_core_plan::vocab::PropId::TestId as u64]);
        let eval = binding.kind != BindingKind::Prop ||
            binding.id != exact_core_plan::vocab::PropId::TestId as u16;
        path.push((row, eval));
    }
    let (mut parent, mut arm) = (node.parent, node.arm);
    while parent.is_some() || arm.is_some() {
        if let Some(id) = arm {
            let r = p.arm(id).region;
            let region = p.region(r);
            let component = p.is_component_region(r);
            let mut row = [3, id.0 as u64, depth as u64, 0, 0, 0, component as u64, 0, 0, 0];
            row[4..6].copy_from_slice(&link(region.parent, region.arm));
            path.push((row, !component));
            if component {
                if depth == 0 { break; }
                depth -= 1;
                let u = p.component_use(exact_plan::ComponentUsesId(chain[depth]));
                (parent, arm) = (u.parent, u.arm);
                let mut row = [4, depth as u64, depth as u64, 0, 0, 0, 0, 0, 0, 0];
                row[4..6].copy_from_slice(&link(parent, arm));
                path.push((row, false));
            } else {
                (parent, arm) = (region.parent, region.arm);
            }
        } else if let Some(id) = parent {
            let n = p.node(id);
            (parent, arm) = (n.parent, n.arm);
            let mut row = [2, id.0 as u64, depth as u64, 0, 0, 0, 0, 0, 0, 0];
            row[4..6].copy_from_slice(&link(parent, arm));
            path.push((row, false));
        }
    }
    for (i, (row, eval)) in path.iter().enumerate() {
        let next = path.get(i + 1).map(|p| p.0).unwrap_or_default();
        let mut reply = [0; 7];
        reply[..4].copy_from_slice(&next[..4]);
        if next[0] == 0 { reply[2] = row[2]; }
        reply[4..6].copy_from_slice(&row[4..6]);
        reply[6] = *eval as u64;
        record(trace, 68, "", &[], row, 0, &reply);
        if hit && *eval && (row[0] == 3) == subject { return; }
    }
    assert!(!hit);
}

fn visible_subject() {
    use exact_core_eval::ResourcePart::Failed;
    let source = r#"component App:
  resource answer = read() as shape number
  view:
    column:
      if failed(answer):
        text "problem" testId="problem"
"#;
    let p = contract::compile(source).unwrap();
    let trace = "resource_condition";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let first = s.take_revision().unwrap();
    s.acknowledge(first.epoch).unwrap();
    let call = s.take_calls().pop().unwrap();
    s.settle_work(call.capability, None).unwrap();
    let slot = s.target("problem").unwrap();
    let sees = s.failure_read_target(&[slot], Some(0), None).unwrap();
    assert!(sees);
    record(trace, 52, "", &[], &[1, 1, 0, 0, 0], 0, &[1]);
    if let Some(row) = s.core().repeated_row(slot) {
        let exact_core::keyed::Scalar::Utf8(address) = &row.fields()[0] else { panic!() };
        assert!(read_chain(&s, &p, slot).is_empty());
        assert!(p.component_uses.is_empty() && p.component_slots.is_empty());
        record(trace, 64, address, &[0], &[0], 0, &[0]);
    }
    visible_path(trace, &p, &s, slot, &[], sees, true);
    record(trace, 65, "", &[], &[1, 0, Failed as u64, 0, 0], 0, &[1]);
}

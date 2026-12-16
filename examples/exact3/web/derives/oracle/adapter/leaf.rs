use crate::derives_k::*;
use exact_kernel_style::PropId;

fn tables(plan: &Plan, access: bool) -> (u32, Vec<u8>, Vec<u32>, Vec<u32>) {
    let facts = [
        plan.router.is_some(),
        !plan.fetches.is_empty(),
        !plan.resources.is_empty(),
        !plan.mutations.is_empty(),
        !plan.derives.is_empty(),
        !plan.timers.is_empty(),
        crate::projection::nodes::controlled(plan),
        false,
        false,
        plan.regions
            .iter()
            .any(|r| r.kind == exact_plan::RegionKind::Each),
    ]
    .into_iter()
    .enumerate()
    .fold(0, |v, (i, b)| v | ((b as u32) << i));
    let slots = plan
        .slots
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let kind = match plan.type_(s.ty).kind {
                TypeKind::String => 1,
                TypeKind::Bool => 2,
                TypeKind::Number => 3,
                _ => 0,
            };
            kind + 4 * s.owner.is_some() as u8
                + 8 * (access && active::writable(plan).contains(&(i as u32))) as u8
        })
        .collect();
    let table = crate::shared_plan_view::view(plan);
    let baked = crate::shared_plan_view::baked(
        plan.regions.len(),
        plan.baked_arms().iter().map(|(r, &i)| (r.0 as usize, i)),
    );
    let component: Vec<_> = (0..plan.regions.len())
        .map(|i| plan.is_component_region(exact_plan::RegionsId(i as u32)) as u8)
        .collect();
    let controls: Vec<_> = plan
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| {
            let control = node.node_type == exact_kernel_style::NodeType::Control as u8;
            8 * control as u8
                + 16 * (control && crate::projection::nodes::needs_control(plan, i, &node)) as u8
        })
        .collect();
    let mut nodes = vec![0; plan.nodes.len() * 3];
    let n = web_derives_children(
        &table.nodes,
        &table.bindings,
        &table.regions,
        &table.arms,
        &baked,
        &component,
        &controls,
        PropId::Virtualized as u32,
        &mut nodes,
    )
    .unwrap();
    assert_eq!(n, plan.nodes.len() as i64);
    let mut arms = vec![];
    for arm in &plan.arms {
        let r = plan.region(arm.region);
        arms.extend([
            r.parent.map_or(0, |x| x.0 + 1),
            r.arm.map_or(0, |x| x.0 + 1),
            (r.kind == exact_plan::RegionKind::Each) as u32,
        ]);
    }
    (facts, slots, nodes, arms)
}
pub(crate) fn flat_controls(plan: &Plan) -> bool {
    let (f, s, n, a) = tables(plan, false);
    web_derives_flat(f, &s, &n, &a).unwrap()
}
pub(crate) fn slots<'a>(plan: &'a Plan) -> &'a BTreeSet<u32> {
    plan.facts.leaf_slots.get_or_init(|| {
        let (f, s, n, a) = tables(plan, true);
        let mut reads = vec![];
        let mut add = |site, prop, shape, expr| {
            for id in active::access(plan, expr, Opcode::LoadSlot) {
                reads.extend([site, id, prop, shape]);
            }
        };
        for (i, node) in plan.nodes.iter().enumerate() {
            for id in node.bindings.iter() {
                let row = plan.binding(id);
                let prop = match (row.kind, PropId::from_wire(row.id)) {
                    (BindingKind::Prop, Some(PropId::Text)) => 1,
                    (BindingKind::Prop, Some(PropId::Value)) => 2,
                    (BindingKind::Prop, Some(PropId::Checked)) => 3,
                    (BindingKind::Prop, Some(PropId::AccessibilityChecked)) => 4,
                    _ => 0,
                };
                let code = exact_plan::bytecode::instructions(plan.code(row.expr))
                    .map(Result::unwrap)
                    .flat_map(|x| [x.op as u32, x.args[0] as u32])
                    .collect::<Vec<_>>();
                add(
                    i as u32 + 1,
                    prop,
                    web_derives_shape_code(&code).unwrap(),
                    row.expr,
                );
            }
            for code in crate::drawing::codes(plan, &node) {
                add(0, 0, 0, code);
            }
        }
        for r in &plan.regions {
            add(0, 0, 0, r.subject);
            add(0, 0, 0, r.key);
        }
        let mut selected = vec![0; s.len()];
        let count = web_derives_leaves(f, &s, &n, &a, &reads, &mut selected).unwrap();
        assert!(count >= 0);
        selected
            .iter()
            .enumerate()
            .filter_map(|(i, &v)| (v == 1).then_some(i as u32))
            .collect()
    })
}
pub(crate) fn enabled(plan: &Plan) -> bool {
    let viewport = crate::viewport_list::enabled(plan);
    let scoped = !viewport && crate::bindings::scoped(plan);
    web_derives_enabled(
        128 * viewport as u32 + 256 * scoped as u32,
        if scoped { slots(plan).len() as u32 } else { 0 },
    )
    .unwrap()
}
fn positions(plan: &Plan, reads: &[u32]) -> Vec<usize> {
    let mut selected = vec![0; plan.slots.len()];
    for &id in slots(plan) {
        selected[id as usize] = 1;
    }
    let mut dst = vec![0; reads.len()];
    let n =
        web_derives_leaf_reads(&selected, reads, crate::resource::slots(plan), &mut dst).unwrap();
    dst.truncate(usize::try_from(n).expect("a read scalar is reached"));
    dst.into_iter().map(|i| i as usize).collect()
}
pub(crate) fn indices(plan: &Plan, codes: &[exact_plan::Code]) -> Vec<usize> {
    if !enabled(plan) {
        return vec![];
    }
    let reads = codes
        .iter()
        .flat_map(|c| active::access(plan, *c, Opcode::LoadSlot))
        .collect::<Vec<_>>();
    positions(plan, &reads)
}
fn emit(mode: u32, flags: u32, src: &str, inputs: &[u32]) -> Result<String, String> {
    let mut dst = vec![0; src.len() + 8192 + inputs.len() * 11];
    let mut issue = [u32::MAX];
    let n =
        web_leaf_updates_emit(mode, flags, src.as_bytes(), inputs, &mut issue, &mut dst).unwrap();
    if n == -3 {
        let count = web_derives_hook_error(issue[0], &mut dst).unwrap();
        dst.truncate(usize::try_from(count).unwrap());
        return Err(String::from_utf8(dst).unwrap());
    }
    dst.truncate(usize::try_from(n).unwrap());
    Ok(String::from_utf8(dst).unwrap())
}
pub(crate) fn turn(plan: &Plan, source: String) -> Result<String, String> {
    emit(enabled(plan) as u32, 0, &source, &[])
}
pub(crate) fn wire(plan: &Plan, script: String) -> Result<String, String> {
    emit(
        2 * enabled(plan) as u32,
        plan.facts.flat_view.get() as u32,
        &script,
        &[],
    )
}
#[cfg(test)]
fn instrument(source: &str) -> Result<String, String> {
    emit(4, 0, source, &[])
}
pub(crate) fn runtime(plan: &Plan, bindings: String) -> Result<String, String> {
    if !enabled(plan) {
        return emit(0, 0, &bindings, &[]);
    }
    let flags = plan.facts.flat_view.get() as u32
        + 2 * crate::mode::changing(plan) as u32
        + 4 * plan.facts.development as u32
        + 8 * (!plan.resource_pages.is_empty() && crate::list_window::enabled(plan)) as u32
        + 16 * plan.facts.shapes.get().is_some_and(|s| s.selected()) as u32
        + 32 * plan.facts.covered_regions.get() as u32;
    let inputs = positions(plan, &Vec::from_iter(slots(plan).iter().copied()))
        .into_iter()
        .map(|v| v as u32)
        .collect::<Vec<_>>();
    emit(3, flags, &bindings, &inputs)
}

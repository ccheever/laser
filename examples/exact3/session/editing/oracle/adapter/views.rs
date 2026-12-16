// Match the eleven tables in Contract's UseViews::new projection.
fn edit_views(plan: &exact_plan::Plan) -> (Vec<u32>, Vec<u8>) {
    const ABSENT: u32 = u32::MAX;
    fn word(n: usize) -> u32 {
        n.try_into().unwrap()
    }
    let mut p = vec![0; 12];
    let mut bytes = plan.code.to_vec();
    macro_rules! table {
        ($n:literal, $r:ident in $rows:expr => $data:expr) => {{
            p[$n] = word(p.len());
            for $r in $rows.iter() {
                p.extend($data)
            }
        }};
    }
    table!(0,r in plan.nodes=>[r.parent.map_or(ABSENT,|i|i.0),r.arm.map_or(ABSENT,|i|i.0),r.bindings.start,r.bindings.len]);
    table!(1,r in plan.arms=>[r.region.0]);
    table!(2,r in plan.regions=>[r.parent.map_or(ABSENT,|i|i.0),r.arm.map_or(ABSENT,|i|i.0),r.kind as u32,r.subject.offset,r.subject.len]);
    table!(3,r in plan.component_defs=>[r.arm.0,r.props.start,r.props.len]);
    table!(4,r in plan.component_uses=>[r.def.0,r.parent.map_or(ABSENT,|i|i.0),r.arm.map_or(ABSENT,|i|i.0),r.args.start]);
    table!(5,r in plan.component_use_frames=>[r.slot_arm.map_or(ABSENT,|i|i.0)]);
    table!(6,r in plan.bindings=>[r.kind as u32,r.id.into(),r.expr.offset,r.expr.len]);
    table!(7,r in plan.derives=>[r.name.0,r.owner.map_or(ABSENT,|i|i.0),r.body.offset,r.body.len,r.unsettled as u32]);
    table!(8,r in plan.args=>[r.expr.offset,r.expr.len]);
    p[9] = word(p.len());
    for text in plan.strings.iter() {
        p.extend([word(bytes.len()), word(text.len())]);
        bytes.extend_from_slice(text.as_bytes());
    }
    table!(10,r in plan.types=>[r.fields.len]);
    p[11] = word(p.len());
    (p, bytes)
}
fn edit_sites(compiled: &Compiled<'_>, path: &Path, head: Span) -> Vec<u32> {
    compiled
        .nodes_at(path, head)
        .flat_map(|i| {
            [
                u32::try_from(i).unwrap(),
                u32::from(compiled.map.node_component(i).is_some()),
            ]
        })
        .collect()
}

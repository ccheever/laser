pub fn interval(p: &Plan) -> Option<exact_core::keyed::schedule::Interval<NodesId>> {
    let [nodes, arms, carriers, regions, uses] = cr_places(p);
    let mut work = vec![0; crate::extent(p.nodes.len(), 3, 0).ok()? as usize];
    let mut span = [0; 3];
    if !regions_k::ffi::cr_interval(
        &nodes, &arms, &carriers, &regions, &uses, &mut work, &mut span,
    )
    .unwrap()
    {
        return None;
    }
    let parent = Some(NodesId(span[0]));
    exact_core::keyed::schedule::Interval::new([(parent, span[1]), (parent, span[2])].into_iter())
}

pub fn layout_parent(p: &Plan, n: &exact_plan::NodesRow) -> Option<NodesId> {
    let [_, arms, carriers, regions, uses] = cr_places(p);
    let id = regions_k::ffi::cr_layout_parent(
        n.parent.map_or(u32::MAX, |n| n.0),
        n.arm.map_or(u32::MAX, |a| a.0),
        crate::count32(p.component_defs.len()).ok()?,
        &arms,
        &carriers,
        &regions,
        &uses,
    )
    .unwrap();
    (id != u32::MAX).then_some(NodesId(id))
}

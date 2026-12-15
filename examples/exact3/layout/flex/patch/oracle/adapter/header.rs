fn p_sides(s: LayoutSides) -> [u32; 4] {
    [s.top, s.right, s.bottom, s.left].map(|x| x.raw() as u32)
}
fn p_rev(r: Option<EstimateRevision>) -> [u32; 3] {
    let v = r.unwrap_or_default().0;
    [r.is_some() as u32, v as u32, (v >> 32) as u32]
}
fn p_header(
    node: NodeKey,
    s: &BoxStyle,
    space: &ConstraintSpace,
    key: bool,
    info: &NodeInfo<'_>,
    n: usize,
    pf: FragmentId,
    provisional: Option<EstimateRevision>,
    ctx: &StepContext<'_>,
    cold: &ColdContext<'_>,
    budget: &Budget,
) -> Vec<u32> {
    let c = ctx.tree.calc_table();
    let mut d = container_words(s, space, c).to_vec();
    let e = info.style_epoch.0;
    d.extend([
        s.align_items as u32,
        node.index,
        node.generation,
        e as u32,
        (e >> 32) as u32,
        n as u32,
    ]);
    d.extend(p_rev(provisional));
    ctx.arena.with(pf, |f| {
        let epoch = f.key.1 .0;
        d.extend([
            f.node.index,
            f.node.generation,
            epoch as u32,
            (epoch >> 32) as u32,
            f.children.len() as u32,
        ]);
        d.extend(p_sides(f.padding));
        d.extend(p_sides(f.border));
        d.extend([
            f.size.width.raw() as u32,
            f.size.height.raw() as u32,
            f.proof as u32,
        ]);
        d.extend(p_rev(f.provisional));
        d.push(f.out_of_flow.len() as u32);
        d.extend(
            [
                f.overflow.x,
                f.overflow.y,
                f.overflow.width,
                f.overflow.height,
            ]
            .map(|x| x.raw() as u32),
        );
        d.push((ctx.arena.space(f.key.0) == space.normalize_for(info.deps, info.hints)) as u32);
    });
    d.extend([
        cold.recording_obs() as u32,
        cold.prev_serial(node).is_some() as u32,
        budget.remaining,
        key as u32,
    ]);
    assert_eq!(d.len(), 138);
    d.extend(calc_words(c));
    d
}
fn p_identity(
    ctx: &StepContext<'_>,
    cold: &ColdContext<'_>,
    ch: NodeKey,
    id: FragmentId,
) -> [u32; 9] {
    let e = ctx.tree.epoch(ch).0;
    let (n, old) = ctx.arena.with(id, |f| (f.node, f.key.1 .0));
    [
        ch.index,
        ch.generation,
        e as u32,
        (e >> 32) as u32,
        cold.has_patched(ch) as u32,
        n.index,
        n.generation,
        old as u32,
        (old >> 32) as u32,
    ]
}

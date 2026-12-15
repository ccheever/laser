type PInput = [u32; 36];
fn p_input(v: &[u32]) -> PInput {
    let mut d = [0; 36];
    d[..v.len()].copy_from_slice(v);
    d
}
fn p_column(s: &BoxStyle, m: &ContainerMetrics, h: U) -> PInput {
    p_input(&[
        m.a as u32,
        s.writing.mode as u32,
        s.flex_direction as u32,
        s.flex_wrap as u32,
        m.c_definite[0] as u32,
        m.c_inner[1].is_some() as u32,
        m.c_max[1].is_some() as u32,
        m.c_min[1].raw() as u32,
        m.c_edges[1].raw() as u32,
        s.overflow[0] as u32,
        s.overflow[1] as u32,
        m.abs_count as u32,
        h.raw() as u32,
        s.justify_content as u32,
    ])
}
fn p_child(
    s: &BoxStyle,
    cs: &BoxStyle,
    ov: LayoutRect,
    off: LayoutPoint,
    h: U,
    left: U,
    w: U,
    proof: HeightProof,
) -> PInput {
    let mut d = p_input(&[
        cs.display as u32,
        cs.position as u32,
        cs.order as u32,
        cs.flex_grow.to_bits(),
        cs.writing.mode as u32,
        cs.writing.direction as u32,
        s.writing.mode as u32,
        s.writing.direction as u32,
        cs.flex_outset.is_some() as u32,
        cs.align_self as u32,
        s.align_items as u32,
    ]);
    for j in 0..4 {
        d[11 + j * 4..15 + j * 4].copy_from_slice(&len_words(cs.margin[j]));
    }
    d[27] = proof as u32;
    d[28..].copy_from_slice(
        &[ov.x, ov.y, ov.width, ov.height, off.x, h, left, w].map(|v| v.raw() as u32),
    );
    d
}
fn p_box(ov: LayoutRect, off: LayoutPoint, size: LayoutSize) -> PInput {
    p_input(
        &[
            ov.x,
            ov.y,
            ov.width,
            ov.height,
            off.x,
            off.y,
            size.width,
            size.height,
        ]
        .map(|v| v.raw() as u32),
    )
}
fn p_keep(
    node: NodeKey,
    space: &ConstraintSpace,
    info: &NodeInfo<'_>,
    n: usize,
    rev: Option<EstimateRevision>,
    ctx: &StepContext<'_>,
    cold: &ColdContext<'_>,
) -> PInput {
    let mut d = p_input(&[
        cold.recording_obs() as u32,
        cold.prev.is_some() as u32,
        node.index,
        node.generation,
    ]);
    if let Some(pf) = cold.prev {
        let serial = cold.prev_serial(node);
        ctx.arena.with(pf, |f| {
            d[4..17].copy_from_slice(&[
                f.node.index,
                f.node.generation,
                n as u32,
                f.children.len() as u32,
                f.out_of_flow.len() as u32,
                rev.is_some() as u32,
                rev.unwrap_or_default().0 as u32,
                f.provisional.is_some() as u32,
                f.provisional.unwrap_or_default().0 as u32,
                (ctx.arena.space(f.key.0) == space.normalize_for(info.deps, info.hints)) as u32,
                serial.is_some() as u32,
                serial.unwrap_or(0) as u32,
                (serial.unwrap_or(0) >> 32) as u32,
            ]);
            d[17] = (rev.unwrap_or_default().0 >> 32) as u32;
            d[18] = (f.provisional.unwrap_or_default().0 >> 32) as u32;
        });
    }
    d
}
fn p_observe(
    keep: Option<u64>,
    a: usize,
    b: usize,
    single: bool,
    inner: [Option<U>; 2],
    def: [bool; 2],
    it: &SimpleItem,
    id: FragmentId,
    ctx: &StepContext<'_>,
    cold: &ColdContext<'_>,
) -> PInput {
    let sp = ctx.arena.with(id, |f| ctx.arena.space(f.key.0));
    let opt = |x: super::support::OptU| x.get().map_or(0x80000000, |x| x.raw() as u32);
    p_input(&[
        cold.recording_obs() as u32,
        keep.is_some() as u32,
        it.obs_flags as u32,
        it.flags as u32,
        a as u32,
        sp.fixed[a].is_some() as u32,
        sp.fixed[b].is_some() as u32,
        def[1] as u32,
        opt(it.size[a]),
        it.min[a].raw() as u32,
        opt(it.max[a]),
        it.target.raw() as u32,
        it.edges[a].raw() as u32,
        it.nat_h.raw() as u32,
        opt(it.nat_block_cap),
        it.nat_min_w.raw() as u32,
        it.nat_w.raw() as u32,
        opt(it.cross_known),
        single as u32,
        inner[b].is_some() as u32,
        it.child_display as u32,
        it.obs_serial as u32,
        (it.obs_serial >> 32) as u32,
    ])
}
fn p_resolve(it: &SimpleItem, prev: Option<FragmentId>, cold: &ColdContext<'_>) -> PInput {
    p_input(&[
        it.child_display as u32,
        cold.has_patched(it.node) as u32,
        prev.is_some() as u32,
        cold.recording_obs() as u32,
    ])
}

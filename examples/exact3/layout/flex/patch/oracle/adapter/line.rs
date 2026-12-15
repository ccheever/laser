fn p_bl(b: Baselines) -> [u32; 4] {
    [
        b.first.is_some() as u32,
        raw(b.first),
        b.last.is_some() as u32,
        raw(b.last),
    ]
}
fn p_line(
    s: &BoxStyle,
    kids: &[NodeKey],
    ctx: &StepContext<'_>,
    m: &ContainerMetrics,
    w: U,
    h: U,
    bl: Baselines,
    list: &ChildList,
    dirty: &[usize],
    record: bool,
    key: bool,
) -> Vec<u32> {
    let calc = ctx.tree.calc_table();
    let mut d = vec![
        kids.len() as u32,
        m.a as u32,
        w.raw() as u32,
        h.raw() as u32,
    ];
    d.extend(p_bl(bl));
    d.extend(m.c_pad.map(|x| x.raw() as u32));
    d.extend(p_sides(m.c_border));
    d.extend(m.c_edges.map(|x| x.raw() as u32));
    d.extend([
        raw(m.item_basis[0]),
        s.align_items as u32,
        record as u32,
        key as u32,
    ]);
    d.extend(len_words(s.gap[1]));
    d.extend((0..4).map(|i| dirty.get(i).copied().unwrap_or_default() as u32));
    d.extend([dirty.len() as u32, calc.fx_entries().1 as u32]);
    for (i, &ch) in kids.iter().enumerate() {
        let c = ctx.tree.node_info(ch);
        let cs = c.style;
        d.extend(style_words(cs, m.item_basis, m.item_basis[0], calc, true));
        d.extend([
            cs.position as u32,
            cs.order as u32,
            cs.float as u32,
            cs.columns.is_some() as u32,
            cs.align_self as u32,
            c.children.len() as u32,
            c.has_leaf as u32,
            c.has_text as u32,
        ]);
        d.extend(len_words(cs.flex_basis));
        let p = list.get(i).unwrap();
        ctx.arena.with(p.fragment, |f| {
            d.extend(space_words(&ctx.arena.space(f.key.0)));
            d.extend([f.size.width, f.size.height, p.offset.x, p.offset.y].map(|x| x.raw() as u32));
            d.extend(p_bl(f.baselines));
            d.extend([0; 2]);
        });
    }
    assert_eq!(d.len(), 32 + kids.len() * 140);
    d.extend(calc_words(calc));
    d
}
fn p_reply(ctx: &StepContext<'_>, ch: NodeKey, id: Option<FragmentId>, run: u64) -> [u32; 16] {
    let mut v = [0; 16];
    let Some(id) = id else {
        v[0] = 2;
        return v;
    };
    let (sz, ov, bl, pr, empty) = prebuilt_info(ctx.arena, id, ctx.tree.style(ch));
    v[0] = 1;
    v[1..7]
        .copy_from_slice(&[sz[0], sz[1], ov.x, ov.y, ov.width, ov.height].map(|x| x.raw() as u32));
    v[7..11].copy_from_slice(&p_bl(bl));
    v[11] = pr as u32;
    v[12] = empty as u32;
    v[13] = ctx
        .arena
        .with(id, |f| ctx.arena.space(f.key.0).fixed[1].is_some() as u32);
    v[14] = run as u32;
    v[15] = (run >> 32) as u32;
    v
}

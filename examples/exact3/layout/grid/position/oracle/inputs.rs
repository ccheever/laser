fn pos_raw(v: LayoutUnit) -> i64 {
    v.raw().into()
}
fn pos_opt(v: Option<LayoutUnit>) -> i64 {
    v.map(pos_raw).unwrap_or(2147483648)
}
fn pos_header(
    ctx: &StepContext<'_>,
    parent: &BoxGeometry,
    size: [LayoutUnit; 2],
    node: NodeKey,
    inherited: Option<OutOfFlow>,
    establishes: bool,
    edges: [[Option<LayoutUnit>; 2]; 2],
) -> [i64; 32] {
    let cs = ctx.tree.style(node);
    let c = ctx.tree.style(ctx.node).absolute_clearance;
    let border = logical_sides(parent.writing, parent.border);
    let cb = inherited.and_then(|x| x.containing_block);
    let b = cb.unwrap_or_default();
    let r = b.padding_box;
    [
        parent.writing.mode as i64,
        parent.writing.direction as i64,
        pos_raw(size[0]),
        pos_raw(size[1]),
        pos_raw(parent.start[0]),
        pos_raw(parent.start[1]),
        pos_raw(parent.edges[0]),
        pos_raw(parent.edges[1]),
        pos_raw(border[0][0]),
        pos_raw(border[0][1]),
        pos_raw(border[1][0]),
        pos_raw(border[1][1]),
        pos_raw(c.top),
        pos_raw(c.right),
        pos_raw(c.bottom),
        pos_raw(c.left),
        cb.is_some() as i64,
        b.writing.mode as i64,
        b.writing.direction as i64,
        pos_raw(r.x),
        pos_raw(r.y),
        pos_raw(r.width),
        pos_raw(r.height),
        pos_opt(edges[0][0]),
        pos_opt(edges[0][1]),
        pos_opt(edges[1][0]),
        pos_opt(edges[1][1]),
        cs.inset_credit as i64,
        inherited.is_some() as i64,
        establishes as i64,
        cs.position as i64,
        cs.writing.mode as i64,
    ]
}
fn pos_edges(
    parent: &BoxStyle,
    cs: &BoxStyle,
    ins: [Option<LayoutUnit>; 4],
    m: [Option<LayoutUnit>; 4],
) -> [i64; 12] {
    let [x, y] = [0, 1].map(|i| item_alignment(parent, cs, i));
    [
        pos_opt(ins[0]),
        pos_opt(ins[1]),
        pos_opt(ins[2]),
        pos_opt(ins[3]),
        pos_opt(m[0]),
        pos_opt(m[1]),
        pos_opt(m[2]),
        pos_opt(m[3]),
        x.0 as i64,
        x.1 as i64,
        y.0 as i64,
        y.1 as i64,
    ]
}
fn pos_style(style: &BoxStyle, child: usize, grid: usize, fixed: bool) -> [i64; 10] {
    [
        (style.size[child] == LengthValue::Auto) as i64,
        (abspos_self_alignment(style, grid) == GridAlignment::Standard(AlignSelf::Stretch)) as i64,
        style.leaf_sizing.is_replaced() as i64,
        style.aspect_ratio.is_some() as i64,
        fixed as i64,
        (style.size[1] == LengthValue::Auto) as i64,
        0,
        0,
        0,
        2147483648,
    ]
}

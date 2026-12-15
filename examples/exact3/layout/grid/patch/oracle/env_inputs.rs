fn raw(v: LayoutUnit) -> i64 {
    v.raw().into()
}
fn val(v: Option<LayoutUnit>) -> i64 {
    raw(v.unwrap_or_default())
}
fn rect_input(ov: LayoutRect, off: LayoutPoint, size: LayoutSize) -> [i64; 8] {
    [
        raw(ov.x),
        raw(ov.y),
        raw(ov.width),
        raw(ov.height),
        raw(off.x),
        raw(off.y),
        raw(size.width),
        raw(size.height),
    ]
}
fn recover_input(
    parent: &BoxStyle,
    cs: &BoxStyle,
    sp: &ConstraintSpace,
    col: Option<LayoutUnit>,
    calc: &CalcTable,
) -> [i64; 24] {
    let axis = col.is_some() as usize;
    let [a, b] = [[3, 1], [0, 2]][axis].map(|i| cs.margin[i]);
    let basis = sp.percent_basis[axis];
    let [x, y] = [a, b].map(|m| resolve_length(m, col, calc).ok());
    let available = match sp.available[axis] {
        Available::Definite(v) => Some(v),
        _ => None,
    };
    let fixed = sp.fixed[axis].map(|p| p.0);
    let edges = box_edges(cs, col, calc).ok().map(|e| e[axis]);
    [
        axis as i64,
        basis.is_some() as i64,
        val(basis),
        (a == LengthValue::Auto) as i64,
        (b == LengthValue::Auto) as i64,
        a.reads_basis(calc) as i64,
        b.reads_basis(calc) as i64,
        x.is_some() as i64,
        y.is_some() as i64,
        val(x.flatten()),
        val(y.flatten()),
        available.is_some() as i64,
        val(available),
        fixed.is_some() as i64,
        val(fixed),
        item_alignment(parent, cs, axis).0 as i64,
        cs.aspect_ratio.is_some() as i64,
        cs.leaf_sizing.is_replaced() as i64,
        (cs.size[axis] == LengthValue::Auto) as i64,
        (cs.min_size[axis] == LengthValue::Auto || cs.min_size[axis].is_zero_px()) as i64,
        (cs.max_size[axis] == LengthValue::Auto) as i64,
        cs.padding.iter().any(|p| p.reads_basis(calc)) as i64,
        edges.is_some() as i64,
        val(edges),
    ]
}
impl PatchEnv<'_, '_> {
    fn eligible_input(&self, ch: NodeKey, info: &NodeInfo<'_>) -> [i64; 24] {
        let cs = info.style;
        let tree = self.ctx.tree;
        [
            cs.display as i64,
            cs.position as i64,
            cs.order as i64,
            (cs.writing == Writing::default()) as i64,
            cs.columns.is_some() as i64,
            info.has_text as i64,
            info.deps.nan_lengths as i64,
            (!info.children.is_empty()) as i64,
            info.has_leaf as i64,
            self.allow_block as i64,
            self.allow_flex as i64,
            self.allow_leaf as i64,
            non_scrolling_overflow(cs) as i64,
            cs.aspect_ratio.is_some() as i64,
            cs.is_scroll_container() as i64,
            cs.overflow[0] as i64,
            cs.overflow[1] as i64,
            cs.leaf_sizing.is_replaced() as i64,
            matches!(cs.leaf_sizing, LeafSizing::Block { .. }) as i64,
            tree.text_style(ch).properties.is_some() as i64,
            (info.has_leaf
                && tree
                    .leaf_source(ch)
                    .flatten()
                    .is_some_and(|s| s.natural_block_is_final())) as i64,
            row_dependent_ratio(cs) as i64,
            item_alignment(self.s, cs, 0).0 as i64,
            item_alignment(self.s, cs, 1).0 as i64,
        ]
    }
}

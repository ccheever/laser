fn availability(v: Available) -> [u32; 2] {
    match v {
        Available::MaxContent => [0, 0],
        Available::MinContent => [1, 0],
        Available::Definite(u) => [2, u.raw() as u32],
    }
}
fn layout_input(
    node: NodeKey,
    s: &BoxStyle,
    space: &ConstraintSpace,
    ctx: &StepContext<'_>,
    enable_fast: bool,
    resume: bool,
    children: &BoxChildren,
    c: &Container,
) -> Vec<u32> {
    let tree = ctx.tree;
    let calc = tree.calc_table();
    let mut d = container_words(s, space, calc).to_vec();
    d.extend(state_words(c));
    let terms = calc_words(calc);
    let keys = tree.children(node);
    d.extend([
        enable_fast as u32,
        ctx.prior.is_some() as u32,
        resume as u32,
        keys.len() as u32,
        children.has_raw_text(tree, node) as u32,
        s.leaf_sizing.is_replaced() as u32,
        s.justify_content as u32,
        availability(space.available[0])[0],
        terms.len() as u32,
    ]);
    d.extend(terms);
    let deps = tree.deps(node);
    d.extend([
        (deps.percentage[0] != 0) as u32,
        (deps.calc[0] != 0) as u32,
        (!tree.text(node).is_empty()) as u32,
    ]);
    for &key in keys {
        let st = tree.style(key);
        d.extend([
            st.display as u32,
            st.position as u32,
            st.writing.mode as u32,
            len_words(st.flex_basis)[0],
            crate::item::keyword_bits(st.flex_item_keywords),
            st.aspect_ratio.is_some() as u32,
        ]);
    }
    d
}
fn layout_args(c: Option<&Container>, args: &[u32]) -> [u32; 48] {
    let mut d = [0; 48];
    let at = if let Some(c) = c {
        d[..33].copy_from_slice(&state_words(c));
        33
    } else {
        0
    };
    d[at..at + args.len()].copy_from_slice(args);
    d
}
impl Layout {
    fn border_args(&self) -> [u32; 48] {
        let fixed = self.space.fixed;
        layout_args(
            Some(&self.c),
            &[
                self.main.raw() as u32,
                self.cross.raw() as u32,
                self.c.writing.mode as u32,
                raw(fixed[0].map(|v| v.0)),
                raw(fixed[1].map(|v| v.0)),
                bits(fixed.map(|v| v.is_some())),
            ],
        )
    }
}

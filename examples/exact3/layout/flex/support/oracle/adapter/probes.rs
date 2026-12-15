fn width_root(tree: &dyn LayoutTree, node: NodeKey, depth: u8) -> Vec<u32> {
    let info = tree.node_info(node);
    let c = tree.calc_table();
    let mut d = style_words(info.style, [None; 2], None, c, false).to_vec();
    d.extend([
        info.children.len() as u32,
        info.has_leaf as u32,
        depth as u32,
    ]);
    d.extend(calc_words(c));
    d
}
fn width_child(s: &BoxStyle) -> [u32; 21] {
    let mut d = [0; 21];
    d[0] = s.display as u32;
    d[1] = s.position as u32;
    d[2] = len_words(s.flex_basis)[0];
    d[3..19].copy_from_slice(&s_lengths(&s.margin));
    d[19] = 2;
    d
}
fn percent_child(tree: &dyn LayoutTree, n: NodeKey, a: usize, depth: u8) -> [u32; 12] {
    let s = tree.style(n);
    let deps = tree.deps(n);
    let own = s.dependencies(tree.calc_table());
    let size = len_words(s.size[a]);
    let k = s.flex_item_keywords;
    [
        (deps.percentage[a] | deps.calc[a] != 0) as u32,
        s.display as u32,
        (own.percentage[a] | own.calc[a] != 0) as u32,
        s.writing.mode as u32,
        s.aspect_ratio.is_some() as u32,
        size[0],
        size[1],
        len_words(s.min_size[a])[0],
        len_words(s.max_size[a])[0],
        k.preferred(0).map_or(0, |x| x as u32)
            | (k.preferred(1).map_or(0, |x| x as u32) << 2)
            | (k.basis().map_or(0, |x| x as u32) << 4),
        depth as u32,
        2,
    ]
}

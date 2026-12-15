fn scan_children(
    tree: &dyn LayoutTree,
    arena: &FragmentArena,
    node: NodeKey,
    parent: &BoxStyle,
    kids: &[NodeKey],
    axis: Option<usize>,
    prev: Option<FragmentId>,
    depth: u8,
    allowed: u8,
    validated: bool,
) -> [u32; 9] {
    let mut d = scan_header(tree, arena, node, parent, kids, depth, validated);
    d.resize(14, 0);
    let mut s = [0; 9];
    s[0] = 262;
    loop {
        flex_k::fx_s_scan(axis.is_some(), &d, &mut s).unwrap();
        match s[0] {
            258 => d[7] = container_is_simple(tree, node, parent) as u32,
            259 => d[9..].copy_from_slice(&scan_row(tree.style(kids[s[2] as usize]))),
            260 | 261 => {
                let ch = kids[s[2] as usize];
                let info = tree.node_info(ch);
                d[13] = s_tag(if s[0] == 260 {
                    abs_child_is_simple(tree, ch, &info, depth, allowed)
                } else {
                    let epoch = prev
                        .and_then(|id| arena.prev_child_at(id, s[3] as usize, ch))
                        .map(|v| v.1);
                    child_is_simple_inner(
                        tree,
                        arena,
                        parent,
                        axis.unwrap_or(s[8] as usize),
                        ch,
                        &info,
                        depth,
                        allowed,
                        flex_k::fx_s_recurse(epoch.is_some(), epoch.unwrap_or_default().0, info.epoch.0)
                            .unwrap(),
                    )
                });
            }
            _ => {
                if s[1] != 0 {
                    arena.set_natural_flag(
                        node,
                        tree.natural_gen().unwrap(),
                        SIMPLE_FLEX_SLOT,
                        s[1] == 2,
                    );
                }
                return s;
            }
        }
    }
}

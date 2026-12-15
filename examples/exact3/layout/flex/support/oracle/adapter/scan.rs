fn scan_header(
    tree: &dyn LayoutTree,
    arena: &FragmentArena,
    node: NodeKey,
    s: &BoxStyle,
    kids: &[NodeKey],
    depth: u8,
    validated: bool,
) -> Vec<u32> {
    let gen = tree.natural_gen();
    let flag = gen.and_then(|g| arena.natural_flag(node, g, SIMPLE_FLEX_SLOT));
    vec![
        gen.is_some() as u32,
        flag.map_or(0, |x| 1 + x as u32),
        depth as u32,
        kids.len() as u32,
        s.aspect_ratio.is_some() as u32,
        s.position as u32,
        validated as u32,
        258,
        s.flex_direction as u32,
    ]
}
fn scan_row(s: &BoxStyle) -> [u32; 5] {
    [
        s.display as u32,
        s.position as u32,
        s.flex_grow.to_bits(),
        s.flex_shrink.to_bits(),
        258,
    ]
}

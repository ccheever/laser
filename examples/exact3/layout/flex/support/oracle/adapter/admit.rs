pub(super) fn s_tag(t: SubtreeCheck) -> u32 {
    match t {
        SubtreeCheck::Yes(h) => h as u32,
        SubtreeCheck::No => 256,
        SubtreeCheck::TooDeep => 257,
    }
}
pub(super) fn s_check(t: u32) -> SubtreeCheck {
    match t {
        0..=255 => SubtreeCheck::Yes(t as u8),
        256 => SubtreeCheck::No,
        257 => SubtreeCheck::TooDeep,
        _ => unreachable!(),
    }
}
fn s_children(tree: &dyn LayoutTree, kids: &[NodeKey]) -> Vec<u32> {
    kids.iter()
        .flat_map(|&n| {
            let s = tree.style(n);
            [s.display as u32, s.position as u32]
        })
        .collect()
}
fn s_style(tree: &dyn LayoutTree, s: &BoxStyle, kids: &[NodeKey], a: usize) -> [u32; 128] {
    let mut d = [0; 128];
    d[..100].copy_from_slice(&style_words(s, [None; 2], None, tree.calc_table(), false));
    let k = s.flex_item_keywords;
    d[100..105].copy_from_slice(&[
        s.position as u32,
        s.float as u32,
        s.columns.is_some() as u32,
        k.preferred(0).map_or(0, |x| x as u32)
            | (k.preferred(1).map_or(0, |x| x as u32) << 2)
            | (k.basis().map_or(0, |x| x as u32) << 4),
        len_words(s.flex_basis)[0],
    ]);
    d[106] = s.leaf_sizing.is_replaced() as u32;
    d[107] = matches!(s.leaf_sizing, LeafSizing::Block { .. }) as u32;
    d[112..117].copy_from_slice(&[
        s.order as u32,
        s.flex_grow.to_bits(),
        s.flex_shrink.to_bits(),
        kids.len() as u32,
        s.align_self as u32,
    ]);
    d[118] = a as u32;
    d[122..126].copy_from_slice(&s.inset.map(|x| len_words(x)[0]));
    d[126] = block_has_only_abs_children(tree, kids) as u32;
    d[127] = 258;
    d
}
fn s_root(tree: &dyn LayoutTree, node: NodeKey, s: &BoxStyle) -> [u32; 128] {
    let mut d = s_style(tree, s, tree.children(node), 0);
    d[109] = (!tree.text(node).is_empty()) as u32;
    d
}
pub(super) fn s_child(
    tree: &dyn LayoutTree,
    ch: NodeKey,
    info: &NodeInfo<'_>,
    parent: AlignItems,
    a: usize,
    depth: u8,
    allowed: u8,
    recurse: bool,
) -> [u32; 128] {
    let mut d = s_style(tree, info.style, info.children, a);
    d[105] = info.has_leaf as u32;
    if info.has_leaf {
        d[108] = tree
            .leaf_source(ch)
            .flatten()
            .is_some_and(|s| s.natural_block_is_final()) as u32;
        d[110] = tree.text_style(ch).properties.is_some() as u32;
    }
    d[109] = info.has_text as u32;
    d[111] = (info.deps.nan_lengths != 0) as u32;
    d[117] = parent as u32;
    d[119..122].copy_from_slice(&[depth as u32, allowed as u32, recurse as u32]);
    d
}

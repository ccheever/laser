use exact_layout::{FragmentArena, FragmentId, LayoutPoint, NodeKey};

pub fn pack(arena: &FragmentArena, root: FragmentId, keys: &[(NodeKey, u32)]) -> Vec<u8> {
    let mut loan = (keys.len() as u32).to_le_bytes().to_vec();
    for (key, view) in keys {
        loan.extend(
            [key.index, key.generation, *view]
                .into_iter()
                .flat_map(u32::to_le_bytes),
        );
    }
    // FragmentArena exposes borrowed children per row. Preserve this
    // order and the raw units, including anonymous layout fragments.
    let mut pending = std::collections::VecDeque::from([(root, LayoutPoint::default())]);
    while let Some((id, offset)) = pending.pop_front() {
        let f = arena.get(id);
        loan.extend(
            [
                f.node.index,
                f.node.generation,
                offset.x.raw() as u32,
                offset.y.raw() as u32,
                f.size.width.raw() as u32,
                f.size.height.raw() as u32,
                f.children.len() as u32,
            ]
            .into_iter()
            .flat_map(u32::to_le_bytes),
        );
        pending.extend(f.children.iter().map(|edge| (edge.fragment, edge.offset)));
    }
    loan
}

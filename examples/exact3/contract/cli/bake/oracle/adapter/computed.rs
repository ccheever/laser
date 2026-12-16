fn computed(tree: &StyleTree, node: &StyleNodeRef<'_>) -> (el::Direction, f32) {
    let mut loan = crate::computed_loan::doc(node.bake_document());
    let mut next = Some(*node);
    while let Some(row) = next {
        crate::computed_loan::append(&mut loan, row, row.bake_starts(), row.bake_bare());
        next = row.parent.and_then(|id| tree.node(id));
    }
    let mut d = [0; 8];
    assert_eq!(cli_k::cli_layout_computed(&loan, &mut d).unwrap(), 8);
    let dir = match u32::from_le_bytes(d[..4].try_into().unwrap()) {
        0 => el::Direction::Ltr,
        1 => el::Direction::Rtl,
        _ => panic!("invalid layout direction"),
    };
    (dir, f32::from_le_bytes(d[4..].try_into().unwrap()))
}

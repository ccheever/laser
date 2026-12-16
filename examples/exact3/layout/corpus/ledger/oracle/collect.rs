fn collect_candidates(document: &Node, witness: Witness) -> Vec<Node> {
    let mut nodes = Vec::new();
    visit(document, &mut nodes);
    let ids: Vec<u32> = nodes
        .iter()
        .map(|n| u32::try_from(n.reduction_id).unwrap())
        .collect();
    crate::lc_ledger::candidates(
        document,
        &ids,
        &[
            witness.id as u32,
            witness.display as u32,
            witness.parent as u32,
        ],
    )
}

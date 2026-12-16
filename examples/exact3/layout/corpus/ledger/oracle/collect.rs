fn collect_candidates(document: &Node, witness: Witness) -> Vec<Node> {
    let mut nodes = Vec::new();
    visit(document, &mut nodes);
    let mut ids = Vec::new();
    let mut edits = Vec::new();
    for (i, node) in nodes.into_iter().enumerate() {
        ids.push(node.reduction_id.try_into().unwrap());
        for [op, j, k] in choices(node, witness.id) {
            edits.push([i as u32, op, j, k]);
        }
    }
    crate::lc_ledger::candidates(
        document,
        &ids,
        &[
            witness.id as u32,
            witness.display as u32,
            witness.parent as u32,
        ],
        &edits,
    )
}

fn move_loan(st: &Session, children: &[u32]) -> Vec<u32> {
    let mut rows = Vec::new();
    for &id in children {
        let item = st.snapshot.item(id);
        let sent = st.sent_nodes.get(&id);
        rows.extend([
            id,
            item.is_some() as u32,
            item.map_or(0, |item| item.node.generation),
            sent.is_some() as u32,
            sent.copied().unwrap_or_default(),
        ]);
    }
    rows
}

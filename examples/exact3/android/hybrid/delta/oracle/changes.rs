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

fn gesture_loan(snap: &Snapshot, rev: Option<&Revision>, nodes: &[(u32, u8)]) -> Vec<u32> {
    let mut x = Vec::new();
    let mut add = |id, kind, mask| {
        let row = snap.row::<Gesture>(id);
        x.extend([
            id,
            kind,
            mask,
            row.is_some() as u32,
            row.map_or(0, |(_, s)| s.len() as u32),
        ]);
    };
    if let Some(rev) = rev {
        for row in &rev.gestures {
            add(row.node, 0, 0);
        }
    }
    for &(id, mask) in nodes {
        add(id, 1, mask as u32);
    }
    if let Some(rev) = rev {
        for r in &rev.removals {
            if r.table == Table::Gesture as u32 {
                add(r.key as u32, 2, 0);
            }
        }
    }
    x
}

fn glyph_loans(
    rev: Option<&Revision>,
    snapshot: &Snapshot,
    engine: &CoreEngine,
    entries: &[(u32, u8)],
) -> (Vec<u32>, Vec<u8>) {
    let (mut rows, mut data) = (Vec::new(), Vec::new());
    let mut add = |kind: u32, id: u32, mask: u32, value: &str| {
        rows.extend([kind, id, mask, data.len() as u32, value.len() as u32]);
        data.extend(value.as_bytes());
    };
    if let Some(ops) = engine
        .tier2_host_handle()
        .and_then(|h| h.downcast_ref::<Box<dyn Tier2SessionOps>>())
    {
        for (i, key) in ops.face_entries_since(0) {
            add(0, i, 0, &key)
        }
        add(4, ops.face_count() as u32, 0, "");
    }
    let wire = |id| {
        snapshot
            .row::<GlyphLines>(id)
            .map_or("", |(_, wire)| wire.as_str())
    };
    if let Some(r) = rev {
        for row in &r.glyph_lines {
            add(1, row.node, 0, wire(row.node))
        }
    }
    for &(id, mask) in entries {
        add(2, id, u32::from(mask), wire(id))
    }
    if let Some(r) = rev {
        for row in &r.removals {
            if row.table == Table::GlyphLines as u32 {
                add(3, row.key as u32, 0, "")
            }
        }
    }
    (rows, data)
}

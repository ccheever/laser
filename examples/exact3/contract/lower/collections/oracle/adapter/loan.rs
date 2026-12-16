// Plan owns the Rust objects. Ranges in this borrow are relative to
// source. K interprets each row, validates the declaration and writes
// the complete envelope.
fn collection_loan(
    d: &Declaration,
    kind: u8,
    paging: Option<&Paging>,
    sites: &[WriteSite],
) -> (Vec<u32>, Vec<u8>, Vec<u32>, Vec<u32>) {
    let optional = |id: Option<SlotsId>| id.map_or(u32::MAX, |v| v.0);
    let writes = sites
        .iter()
        .flat_map(|site| {
            [
                site.action.0,
                site.statement_offset,
                site.operation as u32,
                site.argument.offset,
                site.argument.len,
                optional(site.result),
                optional(site.pending),
            ]
        })
        .collect();
    let mut source = Vec::new();
    let mut ends = Vec::new();
    let mut text = |s: &[u8]| {
        source.extend_from_slice(s);
        ends.push(u32::try_from(source.len()).unwrap());
    };
    text(d.name.as_bytes());
    text(&d.order);
    let cursor = paging.and_then(Paging::body_cursor);
    let (pointer, query) = cursor.unwrap_or_default();
    text(pointer.as_bytes());
    text(query.as_bytes());
    for name in &d.entities {
        text(name.as_bytes());
    }
    if let Some(part) = &d.served {
        for pointer in &part.field_pointers {
            text(pointer.as_bytes());
        }
    }
    let bits = d.pitch.to_bits();
    let meta = vec![
        kind.into(),
        d.shape.0,
        d.key.0,
        d.authority.into(),
        d.region.0,
        bits as u32,
        (bits >> 32) as u32,
        d.pending.0,
        d.current.0,
        d.failure.0,
        d.served.as_ref().map_or(u32::MAX, |s| s.source.0),
        d.served
            .as_ref()
            .and_then(|s| s.second_key)
            .map_or(u32::MAX, |v| v.0),
        u32::try_from(d.entities.len()).unwrap(),
        paging.map_or(0, |p| p.max_pages.into()),
        u32::from(cursor.is_some()),
    ];
    (meta, source, ends, writes)
}

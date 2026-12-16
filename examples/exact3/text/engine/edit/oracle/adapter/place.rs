fn place(
    session: &mut te_edit_cache::host::Session,
    l: &mut Line,
    source: isize,
    flat: isize,
    block: LayoutUnit,
) {
    let (a, b) = l
        .selection_extension
        .as_ref()
        .map_or((u32::MAX, 0), |(r, _)| {
            (
                r.source.start.try_into().unwrap(),
                r.source.end.try_into().unwrap(),
            )
        });
    let mut row = vec![
        l.source.start.try_into().unwrap(),
        l.source.end.try_into().unwrap(),
        l.bytes.start.try_into().unwrap(),
        l.bytes.end.try_into().unwrap(),
        l.block.raw() as u32,
        edit_id(l.discretionary),
        a,
        b,
    ];
    let mut add = |tag: u32, r: &Range<usize>, byte: usize| {
        row.extend([
            tag,
            r.start.try_into().unwrap(),
            r.end.try_into().unwrap(),
            byte.try_into().unwrap(),
        ])
    };
    for t in &l.text_ranges {
        add(3, &t.range.source, t.byte)
    }
    for t in &l.atomics {
        add(1, &t.source, 0)
    }
    for g in &l.glyphs {
        add(0, &g.source, g.glyph.cluster as usize)
    }
    assert!(
        session
            .place(0, &mut row, source as u64, flat as u64, block.raw())
            .unwrap(),
        "mapped paragraph offset"
    );
    let range = |s: &[u32]| s[0] as usize..s[1] as usize;
    l.source = range(&row);
    l.bytes = range(&row[2..]);
    l.block = LayoutUnit::from_raw(row[4] as i32);
    if let Some(b) = &mut l.discretionary {
        *b = row[5] as usize
    }
    if let Some((e, _)) = &mut l.selection_extension {
        e.source = range(&row[6..])
    }
    let mut children = row[8..].chunks_exact(4);
    for t in &mut l.text_ranges {
        let r = children.next().unwrap();
        t.range.source = range(&r[1..]);
        t.byte = r[3] as usize;
    }
    for t in &mut l.atomics {
        t.source = range(&children.next().unwrap()[1..]);
    }
    for g in &mut l.glyphs {
        let r = children.next().unwrap();
        g.source = range(&r[1..]);
        g.glyph.cluster = r[3];
    }
}

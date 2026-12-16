pub(crate) fn encode_glyph_lines_tail(
    buf: &mut Vec<u8>,
    whole: bool,
    rev: Option<&Revision>,
    snapshot: &Snapshot,
    engine: &CoreEngine,
    node_entries: &[(u32, u8)],
    delta_state: &mut Tier2DeltaState,
) {
    let start = crate::ah_k::ah_face_start(&mut delta_state.cursor, whole).unwrap();
    let mut cursor = [u32::try_from(start).unwrap()];
    let (rows, data) = glyph_loans(start as usize, rev, snapshot, engine, node_entries);
    let mut work = vec![0; 3 * (rows.len() / 5) + 1];
    let mut dst = vec![0; 16 + 8 * (rows.len() / 5) + data.len()];
    let n = crate::ah_k::ah_tier2_text_encode_glyph_lines_tail(
        whole,
        rev.is_some(),
        &rows,
        &data,
        &mut cursor,
        &mut work,
        &mut dst,
    )
    .unwrap();
    assert!(crate::ah_k::ah_face_commit(&mut delta_state.cursor, cursor[0], n).unwrap());
    buf.extend(&dst[..usize::try_from(n).unwrap()]);
}

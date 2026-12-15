pub(crate) fn encode_glyph_lines_tail(
    buf: &mut Vec<u8>,
    whole: bool,
    rev: Option<&Revision>,
    snapshot: &Snapshot,
    engine: &CoreEngine,
    node_entries: &[(u32, u8)],
    delta_state: &mut Tier2DeltaState,
) {
    let (rows, data) = glyph_loans(rev, snapshot, engine, node_entries);
    let at = buf.len();
    let before = delta_state.sent_faces;
    original_tail(buf, whole, rev, snapshot, engine, node_entries, delta_state);
    let mut x = vec![whole as u8, rev.is_some() as u8];
    x.extend((before as u32).to_le_bytes());
    x.extend((rows.len() as u32).to_le_bytes());
    for v in rows {
        x.extend(v.to_le_bytes());
    }
    x.extend(data);
    let mut want = (delta_state.sent_faces as u32).to_le_bytes().to_vec();
    want.extend(&buf[at..]);
    crate::ah_trace::emit(6, &x, &want);
}

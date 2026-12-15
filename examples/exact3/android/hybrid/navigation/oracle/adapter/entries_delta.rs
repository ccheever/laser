mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}

fn unpack(rows: &[u64]) -> Vec<EntryDeltaRow> {
    rows.chunks_exact(5)
        .map(|p| EntryDeltaRow {
            visit: p[0],
            node_id: p[1] as u32,
            outlet: (p[1] >> 32) as u32,
            col_x: f32::from_bits(p[2] as u32),
            col_w: f32::from_bits((p[2] >> 32) as u32),
            order: p[3] as u32,
            modal_group: (p[3] >> 32) as u32,
            column: p[4] as u8,
            presentation: (p[4] >> 8) as u8,
            selected: p[4] & (1 << 16) != 0,
            back_guarded: p[4] & (1 << 17) != 0,
            is_back_top: p[4] & (1 << 19) != 0,
            is_back_incoming: p[4] & (1 << 20) != 0,
        })
        .collect()
}

impl EntryDeltaRow {
    pub fn is_placeholder(self) -> bool {
        k::ah_entries_delta_is_placeholder(self.visit).unwrap()
    }
}

pub fn extract_entries_with(
    snapshot: &Snapshot,
    cols: &[ColumnRect],
    range: Option<std::ops::Range<u32>>,
    top: Option<u64>,
) -> Vec<EntryDeltaRow> {
    let raw = scene_rows(snapshot);
    let mut dst = vec![0; raw.len()];
    let ranged = range.is_some();
    let bounds = range.unwrap_or(0..0);
    let n = k::ah_entries_delta_extract_entries_with(
        &raw,
        &columns(cols),
        cfg!(exact_native),
        ranged,
        bounds.start,
        bounds.end,
        top.is_some(),
        top.unwrap_or_default(),
        &mut vec![0; raw.len() / 5],
        &mut dst,
    )
    .unwrap();
    unpack(&dst[..usize::try_from(n).unwrap() * 5])
}

pub fn mark_back_incoming(
    rows: &mut [EntryDeltaRow],
    popped: &[u64],
    cols: &[ColumnRect],
    tabbed: bool,
) {
    let n = rows.len();
    let mut buf = words(rows);
    assert_eq!(
        k::ah_entries_delta_mark_back_incoming(
            &mut buf,
            popped,
            &columns(cols),
            cfg!(exact_native),
            tabbed,
            &mut vec![0; n * 5],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n]
        )
        .unwrap(),
        0
    );
    rows.copy_from_slice(&unpack(&buf));
}

pub fn encode_entries_tail(buf: &mut Vec<u8>, rows: &[EntryDeltaRow]) {
    let mut bytes = vec![0; 8 + 36 * rows.len()];
    let n = k::ah_entries_delta_encode_entries_tail(&words(rows), &mut bytes).unwrap();
    buf.extend_from_slice(&bytes[..usize::try_from(n).unwrap()]);
}

pub fn decode_entries_tail(bytes: &[u8]) -> Option<Vec<EntryDeltaRow>> {
    let mut dst = vec![0; bytes.len() / 36 * 5];
    let n = k::ah_entries_delta_decode_entries_tail(bytes, &mut dst).unwrap();
    if n == -2 {
        return None;
    }
    Some(unpack(&dst[..usize::try_from(n).unwrap() * 5]))
}

pub fn predictive_back_enabled(rows: &[EntryDeltaRow]) -> bool {
    k::ah_entries_delta_predictive_back_enabled(&words(rows)).unwrap()
}

pub fn columns_disjoint_for_occlusion(
    left: Option<&EntryDeltaRow>,
    right: Option<&EntryDeltaRow>,
) -> bool {
    let loan = |r: Option<&EntryDeltaRow>| words(r.copied().as_slice());
    k::ah_entries_delta_columns_disjoint_for_occlusion(&loan(left), &loan(right)).unwrap()
}

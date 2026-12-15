pub use original::{EntryDeltaRow, ENTRIES_TAIL_MAGIC};
use std::io::Write;

fn hex(bytes: impl IntoIterator<Item = u8>) -> String {
    let v: String = bytes.into_iter().map(|b| format!("{b:02x}")).collect();
    if v.is_empty() {
        "-".to_owned()
    } else {
        v
    }
}
fn longs(v: &[u64]) -> String {
    hex(v.iter().flat_map(|x| x.to_le_bytes()))
}
fn capture(
    tag: u8,
    flags: u8,
    bounds: std::ops::Range<u32>,
    top: u64,
    rows: &[u64],
    pops: &[u64],
    cols: &[ColumnRect],
    bytes: &[u8],
    out: &[u64],
) {
    let flags = if cfg!(exact_native) {
        flags
    } else {
        flags | 128
    };
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var("AH_NAV_LOG").unwrap())
        .unwrap();
    let line = format!(
        "{tag} {flags} {} {} {top} {} {} {} {} {}\n",
        bounds.start,
        bounds.end,
        longs(rows),
        longs(pops),
        hex(columns(cols).into_iter().flat_map(u32::to_le_bytes)),
        hex(bytes.iter().copied()),
        longs(out)
    );
    file.write_all(line.as_bytes()).unwrap();
}

pub fn encode_entries_tail(buf: &mut Vec<u8>, rows: &[EntryDeltaRow]) {
    let start = buf.len();
    original::encode_entries_tail(buf, rows);
    let flags = u8::from(original::predictive_back_enabled(rows))
        | (u8::from(rows.first().is_some_and(|r| r.is_placeholder())) << 1);
    capture(
        1,
        flags,
        0..0,
        0,
        &words(rows),
        &[],
        &[],
        &buf[start..],
        &[],
    );
}
pub fn decode_entries_tail(bytes: &[u8]) -> Option<Vec<EntryDeltaRow>> {
    let result = original::decode_entries_tail(bytes);
    capture(
        2,
        result.is_some().into(),
        0..0,
        0,
        &[],
        &[],
        &[],
        bytes,
        &words(result.as_deref().unwrap_or_default()),
    );
    result
}
pub fn mark_back_incoming(
    rows: &mut [EntryDeltaRow],
    pops: &[u64],
    cols: &[ColumnRect],
    tabbed: bool,
) {
    let initial = words(rows);
    original::mark_back_incoming(rows, pops, cols, tabbed);
    capture(
        3,
        tabbed.into(),
        0..0,
        0,
        &initial,
        pops,
        cols,
        &[],
        &words(rows),
    );
}
pub fn extract_entries_with(
    snapshot: &Snapshot,
    cols: &[ColumnRect],
    range: Option<std::ops::Range<u32>>,
    top: Option<u64>,
) -> Vec<EntryDeltaRow> {
    let out = original::extract_entries_with(snapshot, cols, range.clone(), top);
    let flags = u8::from(range.is_some()) | (u8::from(top.is_some()) << 1);
    capture(
        4,
        flags,
        range.unwrap_or(0..0),
        top.unwrap_or_default(),
        &scene_rows(snapshot),
        &[],
        cols,
        &[],
        &words(&out),
    );
    out
}
pub fn predictive_back_enabled(rows: &[EntryDeltaRow]) -> bool {
    encode_entries_tail(&mut Vec::new(), rows);
    original::predictive_back_enabled(rows)
}
pub fn columns_disjoint_for_occlusion(
    a: Option<&EntryDeltaRow>,
    b: Option<&EntryDeltaRow>,
) -> bool {
    let out = original::columns_disjoint_for_occlusion(a, b);
    let flags = u8::from(out) | (u8::from(a.is_some()) << 1) | (u8::from(b.is_some()) << 2);
    capture(
        5,
        flags,
        0..0,
        0,
        &words(a.copied().as_slice()),
        &[],
        &[],
        &[],
        &words(b.copied().as_slice()),
    );
    out
}

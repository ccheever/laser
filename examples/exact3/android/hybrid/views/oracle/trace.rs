use crate::{
    ah_nv_answers::{decoded, parts, words},
    ah_nv_loan::{loan, payload},
    ah_trace::emit,
};
pub(crate) fn split_payload(s: &str) -> (&str, &str) {
    let (a, b) = original_split(s);
    emit(1, s.as_bytes(), &parts(s, a, b).to_le_bytes());
    (a, b)
}
pub fn decode_native_views_tail(s: &[u8]) -> Option<NativeViewTail> {
    let t = original_decode(s);
    emit(2, s, &words(&t.as_ref().map(decoded).unwrap_or_default()));
    t
}
pub(crate) fn live_native_view_payload(s: &Snapshot, id: u32) -> Option<&str> {
    let r = original_payload(s, id);
    let (present, kind, text) = payload(s, id);
    emit(
        3,
        &words(&[
            present as u32,
            kind,
            Kind::NativeView as u32,
            text.len() as u32,
        ]),
        &[r.is_some() as u8],
    );
    r
}
pub(crate) fn rev_touches_native_view_paths(
    s: &Snapshot,
    live: &BTreeSet<u32>,
    flags: &BTreeMap<u32, (bool, bool)>,
    r: &Revision,
) -> bool {
    let v = original_touches(s, live, flags, r);
    let (x, _) = loan(s, &Default::default(), Some(r), live, flags, &[]);
    emit(4, &words(&x), &[v as u8]);
    v
}
pub(crate) fn collect_native_view_flag_updates(
    s: &Snapshot,
    cover: &BTreeSet<u32>,
    rev: Option<&Revision>,
    live: &BTreeSet<u32>,
    flags: &BTreeMap<u32, (bool, bool)>,
) -> Vec<u32> {
    let v = original_collect(s, cover, rev, live, flags);
    let (x, _) = loan(s, cover, rev, live, flags, &[]);
    emit(5, &words(&x), &words(&v));
    v
}
pub(crate) fn record_native_view_path_flags(
    s: &Snapshot,
    cover: &BTreeSet<u32>,
    live: &BTreeSet<u32>,
    flags: &mut BTreeMap<u32, (bool, bool)>,
) {
    let (x, _) = loan(s, cover, None, live, flags, &[]);
    original_record(s, cover, live, flags);
    let mut out = vec![];
    for (&id, &(a, b)) in flags.iter() {
        out.extend([id, 4 + a as u32 + 2 * b as u32]);
    }
    emit(6, &words(&x), &words(&out));
}
pub(crate) fn encode_native_views_tail(
    buf: &mut Vec<u8>,
    whole: bool,
    rev: Option<&Revision>,
    s: &Snapshot,
    entries: &[(u32, u8)],
    live: &mut BTreeSet<u32>,
) -> bool {
    let pos = buf.len();
    let (x, data) = loan(
        s,
        &Default::default(),
        rev,
        live,
        &Default::default(),
        entries,
    );
    let changed = original_encode(buf, whole, rev, s, entries, live);
    let mut input = words(&[x.len() as u32]);
    input.extend(words(&x));
    input.extend(data);
    let mut out = words(&[changed as u32, live.len() as u32]);
    out.extend(live.iter().flat_map(|x| x.to_le_bytes()));
    out.extend(&buf[pos..]);
    emit(7 + whole as u32, &input, &out);
    changed
}

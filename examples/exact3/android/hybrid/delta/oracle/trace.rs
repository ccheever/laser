fn words(x: &[u32]) -> Vec<u8> {
    x.iter().flat_map(|w| w.to_le_bytes()).collect()
}
fn trace(tag: u32, x: &[u32], want: &[u8]) {
    crate::ah_trace::emit(tag, &words(x), want);
}
pub fn wire_role(role: Role) -> u8 {
    let r = orig_wire_role(role);
    trace(1, &[role as u32, cfg!(exact_canvas_images) as u32], &[r]);
    r
}
pub(crate) fn rgba_to_argb(v: u32) -> u32 {
    let r = orig_rgba_to_argb(v);
    trace(2, &[v], &r.to_le_bytes());
    r
}
fn child_authored_inert(s: &Snapshot, entries: &BTreeSet<u32>, id: u32, parent: bool) -> bool {
    let r = orig_child_authored_inert(s, entries, id, parent);
    trace(3, &loan::inert(s, entries, id, parent), &[r as u8]);
    r
}
fn scroll_extent(s: &Snapshot, ids: &[u32], ox: f32, oy: f32) -> (f32, f32) {
    let r = orig_scroll_extent(s, ids, ox, oy);
    let mut x = vec![ox.to_bits(), oy.to_bits()];
    x.extend(loan::tree(s, ids, true, false, &[], None));
    trace(4, &x, &words(&[r.0.to_bits(), r.1.to_bits()]));
    r
}
fn push_str(buf: &mut Vec<u8>, s: &str) {
    let start = buf.len();
    orig_push_str(buf, s);
    crate::ah_trace::emit(5, s.as_bytes(), &buf[start..]);
}
fn encode_motion(buf: &mut Vec<u8>, s: &Snapshot, p: Option<&Revision>, nodes: &[(u32, u8)]) {
    let pos = buf.len();
    orig_encode_motion(buf, s, p, nodes);
    trace(6, &loan::motion(s, p, nodes), &buf[pos..]);
}

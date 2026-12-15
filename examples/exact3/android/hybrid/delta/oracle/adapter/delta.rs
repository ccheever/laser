use crate::ah_k as k;
fn put(buf: &mut Vec<u8>, n: usize, f: impl FnOnce(&mut [u8]) -> u32) {
    let p = buf.len();
    buf.resize(p + n, 0);
    let count = f(&mut buf[p..]) as usize;
    assert!(count <= n);
    buf.truncate(p + count);
}
pub fn wire_role(role: Role) -> u8 {
    k::ah_delta_wire_role(role as u32, cfg!(exact_canvas_images)).unwrap()
}
pub(crate) fn rgba_to_argb(v: u32) -> u32 {
    k::ah_delta_rgba_to_argb(v).unwrap()
}
fn child_authored_inert(s: &Snapshot, entries: &BTreeSet<u32>, id: u32, parent: bool) -> bool {
    let [p, a, b, c, d] = loan::inert(s, entries, id, parent);
    k::ah_delta_child_inert(p != 0, a != 0, b != 0, c != 0, d != 0).unwrap()
}
fn scroll_extent(s: &Snapshot, ids: &[u32], ox: f32, oy: f32) -> (f32, f32) {
    let x = loan::tree(s, ids, true, false, &[], None);
    let r = k::ah_delta_extent(&x, ox.to_bits(), oy.to_bits(), &mut vec![0; x.len() * 3]).unwrap();
    assert_ne!(r, u64::MAX);
    (f32::from_bits(r as u32), f32::from_bits((r >> 32) as u32))
}
fn push_str(buf: &mut Vec<u8>, s: &str) {
    put(buf, s.len() + 4, |b| {
        k::ah_delta_string(s.as_bytes(), b).unwrap()
    })
}
fn encode_motion(buf: &mut Vec<u8>, s: &Snapshot, p: Option<&Revision>, nodes: &[(u32, u8)]) {
    let x = loan::motion(s, p, nodes);
    let mut work = vec![0; x[6] as usize];
    put(buf, 8 + 88 * work.len(), |b| {
        k::ah_delta_motion(&x, &mut work, b).unwrap()
    });
}

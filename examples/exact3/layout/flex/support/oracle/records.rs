pub(super) fn save_s(op: u32, d: &[u32], q: &[u32]) {
    if !cfg!(target_arch = "wasm32") {
        let mut v = vec![op as u64, d.len() as u64, q.len() as u64];
        v.extend(d.iter().chain(q).map(|&x| x as u64));
        crate::trace::save(&v);
    }
}
fn s_single(op: u32, d: &[u32], v: u64) {
    save_s(op, d, &[v as u32, (v >> 32) as u32])
}

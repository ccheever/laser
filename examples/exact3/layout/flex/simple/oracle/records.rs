pub(super) fn save_i(op: u32, d: &[u32], q: &[u32]) {
    if !cfg!(target_arch = "wasm32") {
        let mut v = vec![op as u64, d.len() as u64, q.len() as u64];
        v.extend(d.iter().chain(q).map(|&x| x as u64));
        crate::trace::save(&v);
    }
}

// Early returns and failed services must also yield a refusal vector.
struct InlineTrace(u32, Vec<u32>, Vec<u32>);
impl Drop for InlineTrace {
    fn drop(&mut self) {
        if !self.2.is_empty(){save_i(self.0,&self.1,&self.2);}
    }
}

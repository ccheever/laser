pub fn js(n: f64) -> String {
    crate::string(|buf| num_k::num_js(buf, n.to_bits()))
}
pub fn push_js(n: f64, out: &mut String) {
    out.push_str(&crate::string(|buf| {
        num_k::num_push_js(buf, 0, n.to_bits())
    }));
}

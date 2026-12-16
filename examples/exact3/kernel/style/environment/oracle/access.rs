// Private forwarding for the differential example only.
#[doc(hidden)]
pub fn probe_named(name: &str, indices: &[&str]) -> Result<Dimension, EnvRefusal> {
    env::named(name, indices)
}
#[doc(hidden)]
pub fn probe_decode(kind: u8, plus: f32, x: u8, y: u8) -> Option<Dimension> {
    env::decode(kind, plus, x, y)
}
#[doc(hidden)]
pub fn probe_browser(text: &str) -> String {
    let c = Comparison::substitution(text, StyleId::Width);
    let mut dst = String::new();
    env::browser_css(c, &mut dst);
    dst
}
#[doc(hidden)]
pub fn probe_wide(var: env::SegmentVar, x: u8, y: u8, e: &env::Env) -> Option<f64> {
    env::resolve_wide(var, x, y, e)
}
#[doc(hidden)]
pub fn probe_term(text: &str) -> Result<Dimension, EnvRefusal> {
    env::term(text)
}

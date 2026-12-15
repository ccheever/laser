// Private forwarding for the differential example only.
#[doc(hidden)]
pub fn probe_named(name: &str, indices: &[&str]) -> Result<Dimension, EnvRefusal> {
    env::named(name, indices)
}
#[doc(hidden)]
pub fn probe_decode(kind: u8, plus: f32, x: u8, y: u8) -> Option<Dimension> {
    env::decode(kind, plus, x, y)
}

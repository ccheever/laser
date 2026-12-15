#[cfg(test)]
fn rem_f64(a: f64, b: f64) -> f64 {
    f64::from_bits(super::k::ce_rem(a.to_bits(), b.to_bits()).unwrap())
}

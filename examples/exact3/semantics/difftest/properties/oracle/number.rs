pub(crate) fn number(value: &str) -> Option<f64> {
    let mut bits = 0;
    crate::dt_ffi::dt_script_number(value.as_bytes(), &mut bits).unwrap().then(|| f64::from_bits(bits))
}

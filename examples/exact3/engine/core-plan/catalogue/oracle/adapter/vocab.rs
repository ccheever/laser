pub fn list_row_inset(column: Column) -> Option<f32> {
    let v = crate::k::cp_list_row_inset(column as u32).unwrap();
    (v != u32::MAX).then(|| f32::from_bits(v))
}
pub fn f64_fract_is_zero(n: f64) -> bool {
    crate::k::cp_f64_fract_is_zero(n.to_bits()).unwrap()
}
pub(crate) fn f64_round(n: f64) -> f64 {
    f64::from_bits(crate::k::cp_f64_round(n.to_bits()).unwrap())
}
pub(crate) fn f64_ceil(n: f64) -> f64 {
    f64::from_bits(crate::k::cp_f64_ceil(n.to_bits()).unwrap())
}

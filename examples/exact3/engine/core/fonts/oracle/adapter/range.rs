pub fn font_size(points: f64) -> Result<Ranged, CoreFault> {
    let v = core_k::core_range_font_size(points.to_bits()).unwrap();
    if v == 1 << 63 {
        return Err(REFUSED);
    }
    Ok(Ranged {
        units: (v >> 32) as i32,
        precise: v as u32,
    })
}
pub(super) fn points(units: i32, precise: u32) -> f32 {
    f32::from_bits(core_k::core_font_points(units, precise).unwrap())
}
pub(super) fn em_length(size: f32, multiple: f32) -> Result<f32, CoreFault> {
    let v = core_k::core_em_length(size.to_bits(), multiple.to_bits()).unwrap();
    if v == 1 << 63 {
        Err(REFUSED)
    } else {
        Ok(f32::from_bits(v as u32))
    }
}

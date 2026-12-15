pub(super) fn pref(p: Preferences) -> [u8; 11] {
    [
        p.reduced_motion as u8,
        p.reduced_transparency as u8,
        p.contrast as u8,
        p.dark as u8,
        p.pointer as u8,
        p.hover as u8,
        p.gamut as u8,
        p.high_dynamic_range as u8,
        p.display_mode as u8,
        p.bold_text as u8,
        p.update as u8,
    ]
}
pub(super) fn view(v: Viewport) -> Vec<u8> {
    let mut b = Vec::new();
    for x in [
        v.width,
        v.height,
        v.device_pixel_ratio.unwrap_or_default(),
        v.keyboard_height,
    ] {
        b.extend(x.to_le_bytes());
    }
    b.push(v.device_pixel_ratio.is_some() as u8);
    b.extend(v.preferences.bits().to_le_bytes());
    b.push(v.fold.posture as u8);
    b.extend(v.fold.cols.to_le_bytes());
    b.extend(v.fold.rows.to_le_bytes());
    b
}
pub(super) fn grid(x: f64, y: f64, c: u32, r: u32, g: f64) -> Vec<u8> {
    let mut b = Vec::new();
    for z in [x, y, g] {
        b.extend(z.to_le_bytes())
    }
    b.extend(c.to_le_bytes());
    b.extend(r.to_le_bytes());
    b
}

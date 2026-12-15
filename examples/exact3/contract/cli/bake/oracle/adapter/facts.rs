use exact_plan::Plan;
use exact_plan_analysis::viewport::Viewport;

pub fn pack(
    p: &Plan,
    index: u32,
    args: u32,
    vp: Viewport,
    epoch: f64,
    offset: f64,
    font: f32,
    locale: &str,
    grants: &str,
) -> Vec<u8> {
    let mut b = super::bake_loan::pack(p);
    for value in [index, args] {
        b.extend(value.to_le_bytes());
    }
    for v in [epoch, offset] {
        b.extend(v.to_le_bytes());
    }
    b.extend(font.to_le_bytes());
    for x in [
        vp.width,
        vp.height,
        vp.device_pixel_ratio.unwrap_or_default(),
        vp.keyboard_height,
    ] {
        b.extend(x.to_le_bytes());
    }
    b.push(vp.device_pixel_ratio.is_some() as u8);
    b.extend(vp.preferences.bits().to_le_bytes());
    b.push(vp.fold.posture as u8);
    b.extend(vp.fold.cols.to_le_bytes());
    b.extend(vp.fold.rows.to_le_bytes());
    b.extend(u32::try_from(locale.len()).unwrap().to_le_bytes());
    b.extend(locale.as_bytes());
    b.extend(grants.as_bytes());
    b
}

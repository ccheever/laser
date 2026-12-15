fn viewport_bytes(v: exact_plan_analysis::viewport::Viewport) -> Vec<u8> {
    let mut data = vec![];
    for n in [
        v.width,
        v.height,
        v.device_pixel_ratio.unwrap_or(0.),
        v.keyboard_height,
    ] {
        data.extend(n.to_le_bytes());
    }
    data.push(v.device_pixel_ratio.is_some() as u8);
    data.extend(v.preferences.bits().to_le_bytes());
    data.push(v.fold.posture as u8);
    data.extend(v.fold.cols.to_le_bytes());
    data.extend(v.fold.rows.to_le_bytes());
    data
}
fn fields_for(p: &exact_plan::Plan, ty: exact_plan::TypesId) -> (u32, Vec<u8>, Vec<u8>) {
    let t = p.type_(ty);
    let mut names = vec![];
    let mut kinds = vec![];
    for id in t.fields.iter() {
        let field = p.field(id);
        names.extend(p.str(field.name).as_bytes());
        names.push(0);
        kinds.push(p.type_(field.ty).kind as u8);
    }
    (t.kind as u32, names, kinds)
}

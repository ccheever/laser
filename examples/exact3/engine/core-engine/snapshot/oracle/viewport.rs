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

// Only the columns consulted by type_zero. Offsets use plan-analysis ABI.
fn snapshot_types(p: &exact_plan::Plan) -> Vec<u8> {
    fn table(b: &mut Vec<u8>, slot: usize, n: usize) {
        let off = (b.len() as u32).to_le_bytes();
        b[4 * slot..4 * slot + 4].copy_from_slice(&off);
        b.extend((n as u32).to_le_bytes());
    }
    let mut b = vec![0; 96];
    table(&mut b, 1, p.strings.iter().len());
    for s in p.strings.iter() {
        b.extend((s.len() as u32).to_le_bytes());
        b.extend(s.as_bytes());
    }
    table(&mut b, 2, p.types.iter().len());
    for t in p.types.iter() {
        for word in [
            t.kind as u32,
            t.elem.map_or(!0, |x| x.0),
            t.fields.start,
            t.fields.len,
            t.name.0,
        ] {
            b.extend(word.to_le_bytes());
        }
    }
    table(&mut b, 3, p.fields.iter().len());
    for f in p.fields.iter() {
        b.extend(f.name.0.to_le_bytes());
        b.extend(f.ty.0.to_le_bytes());
    }
    b
}

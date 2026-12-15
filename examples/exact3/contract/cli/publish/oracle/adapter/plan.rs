use exact_plan::Plan;

fn word(b: &mut Vec<u8>, value: u32) {
    b.extend(value.to_le_bytes());
}

fn table(b: &mut Vec<u8>, index: usize, n: usize) {
    let pos = u32::try_from(b.len()).unwrap();
    b[index * 4..index * 4 + 4].copy_from_slice(&pos.to_le_bytes());
    word(b, n.try_into().unwrap());
}

// The four plan-analysis tables consumed by shape checks, plus resource names.
pub fn pack(p: &Plan) -> Vec<u8> {
    let mut b = vec![0; 96];
    table(&mut b, 1, p.strings.iter().len());
    for name in p.strings.iter() {
        word(&mut b, name.len().try_into().unwrap());
        b.extend(name.as_bytes());
    }
    table(&mut b, 2, p.types.len());
    for t in &p.types {
        for v in [
            t.kind as u32,
            t.elem.map_or(!0, |e| e.0),
            t.fields.start,
            t.fields.len,
            t.name.0,
        ] {
            word(&mut b, v);
        }
    }
    table(&mut b, 3, p.fields.len());
    for f in &p.fields {
        word(&mut b, f.name.0);
        word(&mut b, f.ty.0);
    }
    table(&mut b, 4, p.resources.len());
    for r in &p.resources {
        for v in [
            r.source.0,
            r.ty.0,
            r.args.start,
            r.args.len,
            r.placeholder.map_or(!0, |x| x.0),
            r.placeholder_value.offset,
            r.placeholder_value.len,
        ] {
            word(&mut b, v);
        }
    }
    table(&mut b, 5, p.args.len());
    for r in &p.args {
        word(&mut b, r.expr.offset);
        word(&mut b, r.expr.len);
    }
    table(&mut b, 6, p.derives.len());
    for r in &p.derives {
        word(&mut b, r.body.offset);
        word(&mut b, r.body.len);
        word(&mut b, r.unsettled as u32);
    }
    table(&mut b, 17, p.code.len());
    b.extend_from_slice(&p.code);
    let extent = u32::try_from(b.len()).unwrap();
    b[88..92].copy_from_slice(&extent.to_le_bytes());
    for r in &p.resources {
        word(&mut b, r.name.0);
    }
    b
}

// Extend the bake loan with the canvas names after the resource names.
pub fn surface_loan(p: &Plan) -> Vec<u8> {
    let mut b = pack(p);
    for canvas in &p.surfaces {
        word(&mut b, canvas.name.0);
    }
    b
}

impl Default for Sample {
    fn default() -> Self {
        let mut schema = 6u32.to_le_bytes().to_vec();
        for (name, kind) in [
            ("mode", 2),
            ("images", 2),
            ("colors", 0),
            ("log", 0),
            ("printed", 2),
            ("seq", 0),
        ] {
            schema.push(kind);
            crate::cd_text(&mut schema, name);
            schema.extend(0u32.to_le_bytes());
        }
        let mut dst = [0; 128];
        let n = crate::k::cd_terminal_default(&schema, &mut dst).unwrap();
        let Value::Record(v) = Value::from_bytes(&dst[..n as usize]).unwrap() else {
            unreachable!()
        };
        Self {
            mode: v[0].text().into(),
            images: v[1].text().into(),
            colors: v[2].as_number().unwrap() as u8,
            log: v[3].as_number().unwrap() as u64,
            printed: v[4].text().into(),
            seq: v[5].as_number().unwrap() as u64,
        }
    }
}

pub fn project(plan: &Plan, ty: TypesId, sample: &Sample) -> Option<Value> {
    let (schema, _) = crate::host_facts::host_shape(plan, ty, false)?;
    let max = sample
        .mode
        .len()
        .max(sample.images.len())
        .max(sample.printed.len());
    let mut dst = vec![0; 5 + (9 + max) * plan.type_(ty).fields.len as usize];
    let n = crate::k::cd_terminal_dispatch(
        1,
        &schema,
        sample.mode.as_bytes(),
        sample.images.as_bytes(),
        sample.printed.as_bytes(),
        sample.colors,
        sample.log,
        sample.seq,
        &mut dst,
    )
    .unwrap();
    Value::from_bytes(&dst[..n as usize]).ok()
}

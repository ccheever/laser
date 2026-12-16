fn cd_tables(plan: &Plan) -> (Vec<u32>, Vec<u32>, Vec<u8>) {
    let mut types = Vec::new();
    let mut fields = Vec::new();
    for (i, t) in plan.types.iter().enumerate() {
        types.extend([
            t.kind as u32,
            t.name.0,
            t.elem.map_or(u32::MAX, |e| e.0),
            t.fields.start,
            t.fields.len,
            plan.list_maximum(TypesId(i.try_into().unwrap()))
                .map_or(0, |v| v.get()),
        ]);
    }
    for f in &plan.fields {
        fields.extend([f.name.0, f.ty.0]);
    }
    let mut pool=Vec::new();
    let offsets:Vec<_>=plan.strings.iter().map(|s|{
        let pos=u32::try_from(pool.len()).unwrap();
        cd_text(&mut pool,s);
        pos
    }).collect();
    let mut names=vec![0;pool.len()];
    let used=k::cd_schema_names(&mut types,&mut fields,&offsets,&pool,&mut names).unwrap();
    assert!(used as usize<=names.len());
    names.truncate(used as usize);
    (types, fields, names)
}

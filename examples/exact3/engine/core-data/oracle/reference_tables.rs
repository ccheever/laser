fn cd_tables(plan: &Plan) -> (Vec<u32>, Vec<u32>, Vec<u8>) {
    let mut types = Vec::new();
    let mut fields = Vec::new();
    let mut names = Vec::new();
    let mut offsets = BTreeMap::new();
    let mut name = |id: exact_plan::StrId| {
        *offsets.entry(id.0).or_insert_with(|| {
            let at = u32::try_from(names.len()).unwrap();
            let text = plan.str(id);
            names.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
            names.extend(text.as_bytes());
            at
        })
    };
    for (i, t) in plan.types.iter().enumerate() {
        types.extend([
            t.kind as u32,
            name(t.name),
            t.elem.map_or(u32::MAX, |e| e.0),
            t.fields.start,
            t.fields.len,
            plan.list_maximum(TypesId(i.try_into().unwrap()))
                .map_or(0, |v| v.get()),
        ]);
    }
    for f in &plan.fields {
        fields.extend([name(f.name), f.ty.0]);
    }
    (types, fields, names)
}

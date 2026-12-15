// Transfer the immutable plan type tables, preserving list caps and the
// string-enum member spans. Keep one row per plan type.
fn data_conforms(plan:&exact_plan::Plan,ty:TypesId,value:&Value)->bool {
    let mut rows=Vec::new();
    let mut members=Vec::new();
    let mut strings=Vec::new();
    for (i,row) in plan.types.iter().enumerate() {
        rows.extend([row.kind as u32,row.elem.map_or(u32::MAX,|e|e.0),
            row.fields.start,row.fields.len,plan.list_maximum(TypesId(i as u32)).map_or(0,|n|n.get())]);
    }
    for field in &plan.fields {
        let bytes=plan.str(field.name).as_bytes();
        members.extend([field.ty.0,strings.len() as u32,bytes.len() as u32]);
        strings.extend_from_slice(bytes);
    }
    match k::web_data_conforms(&value.to_bytes(),ty.0,&rows,&members,&strings).unwrap(){
        0=>false,
        1=>true,
        // A host callback may supply a Value outside the plan wire's
        // finite/depth limits. Preserve the reference's in-memory check.
        2=>value.conforms(plan,ty),
        code=>panic!("invalid schema or exhausted answer projection {code}")
    }
}

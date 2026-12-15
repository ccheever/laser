    let rows=checked.file.routes.as_ref().map_or(&[][..], |r|r.rows.as_slice());
    let mut text=vec![];
    let mut attrs=vec![];
    let mut fields=vec![];
    for (i,row) in rows.iter().enumerate() {
        for field in &row.fields {
            let external=contract_types::routes::is_external_pages_call(&field.value,&checked.types.shapes);
            attrs.extend([u32::try_from(i).unwrap(),u32::try_from(text.len()).unwrap(),
                u32::try_from(field.name.len()).unwrap(),u32::from(external)]);
            text.extend(field.name.as_bytes());
            fields.push((row,field));
        }
    }
    let mut selected=vec![0;rows.len()];
    let n=cl_ffi::cl_compile_route_pages_plan(&text,&attrs,&mut selected).unwrap();
    let pure_rows: Vec<_>=selected[..n as usize].iter().map(|&i|fields[i as usize]).collect();
    evaluate(checked,vec![0;pure_rows.len()],|i,_|&pure_rows[i].1.value,
        |i,code,_| {
            let (row,field)=pure_rows[i];
            RoutePagesItem{route_name:row.name.clone(),pattern:row.pattern.clone(),span:field.span,code}
        },|i|pure_rows[i].1.span)
}

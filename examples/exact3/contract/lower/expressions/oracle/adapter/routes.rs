    let Some(routes)=&checked.file.routes else { return Ok(None) };
    let mut text=vec![];
    let mut attrs=vec![];
    let mut fields=vec![];
    for (i,row) in routes.rows.iter().enumerate() {
        for field in &row.fields {
            let external=contract_types::routes::is_external_pages_call(&field.value,&checked.types.shapes);
            attrs.extend([u32::try_from(i).unwrap(),u32::try_from(text.len()).unwrap(),
                u32::try_from(field.name.len()).unwrap(),u32::from(external)]);
            text.extend(field.name.as_bytes());
            fields.push((row,field));
        }
    }
    let mut selected=vec![0;routes.rows.len()];
    let n=cl_ffi::cl_compile_route_pages_plan(&text,&attrs,&mut selected).unwrap();
    if n==0 {return Ok(None)}
    let pure_rows: Vec<_>=selected[..n as usize].iter().map(|&i|fields[i as usize]).collect();

fn define<'a>(
    attrs: &[&'a Attr],
    scopes: &mut [Scope<'a>],
    remaining: &mut usize,
) -> Result<(), SyntaxError> {
    let n=attrs.len();
    let mut values=Vec::new();
    let mut bytes=Vec::new();
    let mut rows=vec![0;n*4];
    for (i,a) in attrs.iter().enumerate() {
        let text = match (literal(&a.value), &a.value) {
            (Some(text), _) => text.to_owned(),
            (_, Expr::Number(value, _)) => value.to_string(),
            _ => return Err(manual(a.span,format!("pass the computed value of {} explicitly",a.name))),
        };
        let value=css::resolve(&text,&[],false,remaining).map_err(|why|manual(a.span,why))?;
        let start=rows.len();
        let word=|n:usize|u32::try_from(n).unwrap();
        rows[i*4..i*4+4].copy_from_slice(&[word(bytes.len()),word(a.name.len()),word(start),word(value.reads.len())]);
        bytes.extend_from_slice(a.name.as_bytes());
        for name in value.reads {
            rows.extend([word(bytes.len()),word(name.len())]);
            bytes.extend_from_slice(name.as_bytes());
        }
        values.push(text);
    }
    let mut order=vec![0;n];
    let mut cycle=[0];
    let count=cli_k::order::cli_edits_order(&bytes,&rows,n.try_into().unwrap(),&mut vec![0;n],
        &mut vec![0;n],&mut vec![0;n],&mut order,&mut cycle).unwrap();
    for &index in &order[..usize::try_from(count).unwrap()]{
        let a=attrs[index as usize];
        let value=css::resolve(&values[index as usize],scopes,true,remaining).map_err(|why|manual(a.span,why))?;
        scopes.last_mut().unwrap().insert(a.name.as_str(),value);
    }
    if cycle[0]!=u32::MAX {
        let a=attrs[cycle[0] as usize];
        return Err(manual(a.span,format!("{} depends on a property cycle; resolve its value before migration",a.name)));
    }
    Ok(())
}

    let (names,ends)=crate::kw::table(exports.iter().filter_map(Value::as_str));
    let required:Vec<&str>=schema.operations.iter().map(|op|op.name.as_str())
        .chain(schema.streams.iter().map(|op|op.name.as_str()))
        .chain(schema.published_values.iter().map(|op|op.name.as_str())).collect();
    let (data,req)=crate::kw::table(required.iter().copied());
    let validate=|imports|crate::kw::k::web_modules_local_exports(outputs.len().try_into().unwrap(),
        (!schema.views.is_empty()).into(),&names,&ends,&data,&req,imports).unwrap();
    match validate(0) {
        -6=>return Err(format!("{file}: export a roster for the declared views")),
        n if n<=-9=>return Err(format!("{file}: missing export {} or implementation(context)",required[(-9-n) as usize])),
        0|-8=>(),
        n=>panic!("bad provider metadata {n}")
    }

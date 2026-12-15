    let kinds=wire::kinds(fields);
    let tags=wire::tags(row);
    let mut dst=vec![0;fields.len()];
    if !k::eo_row(shape,row.shape,row.version,served_order,&kinds,&tags,&mut dst).unwrap() {
        return Err("a row of another shape");
    }
    let values=dst.into_iter().zip(&row.fields).map(|(op,v)|{
        let value=match (op&7,v) {
            (0,_)=>return Value::Option(None),
            (2,records::Value::Signed(n))=>Value::Number(f64::from_bits(k::eo_signed(*n).unwrap())),
            (3,records::Value::Number(n))=>Value::Number(*n),
            (4,records::Value::Boolean(b))=>Value::Bool(*b),
            (5,records::Value::Text(s))=>Value::str(s),
            _=>unreachable!("invalid conversion"),
        };
        if op&8==0 {value} else {Value::some(value)}
    }).collect();
    Ok(Value::record(values))

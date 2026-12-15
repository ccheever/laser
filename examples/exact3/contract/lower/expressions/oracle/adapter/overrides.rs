    let named_args: Vec<_> = args.iter().filter_map(|a| {
        if let Expr::NamedArg(name, value, _) = a {
            let index = l.types.shapes.field(shape,name).map_or(u32::MAX,|(i,_)|u32::try_from(i).unwrap());
            Some((index,value.as_ref()))
        } else {None}
    }).collect();
    let indices:Vec<_> = named_args.iter().map(|(i,_)|*i).collect();
    let mut slots=vec![0;fields.len()];
    let _work=cl_ffi::cl_expr_overrides(&indices,&mut slots).unwrap();
    #[cfg(test)]
    RECORD_FIELD_LOOKUPS.with(|count| count.set(count.get()+_work as usize));
    let overrides=slots.iter().map(|&slot|named_args.get(slot as usize).map(|(_,value)|*value));
    for (i, ((field, want_ty), named)) in fields.iter().zip(overrides).enumerate() {

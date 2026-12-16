    let mut types=Vec::new();
    let mut fields=Vec::new();
    let mut names=Vec::new();
    for row in &plan.types {
        match row.kind {
            TypeKind::List | TypeKind::Option => types.extend([if row.kind==TypeKind::List {2}else{1},row.elem.map_or(u32::MAX,|t|t.0),0]),
            TypeKind::Record => {
                types.extend([3,fields.len() as u32/3,row.fields.len]);
                for id in row.fields.iter() {
                    let f=plan.field(id);
                    let n=plan.str(f.name);
                    fields.extend([f.ty.0,names.len() as u32,n.len() as u32]);
                    names.extend(n.as_bytes());
                }
            }
            _=>types.extend([0,0,0])
        }
    }
    let mut dst=vec![0;(value.len()+128).min(u32::MAX as usize)];
    let mut detail=[0];
    loop {
        let n=k::web_data_encode_arg(&types,&fields,&names,ty.0,value.as_bytes(),depth.try_into().unwrap_or(u32::MAX),!plan.resource_pages.is_empty(),&mut dst,&mut detail).unwrap();
        if n==-1 {
            assert!(dst.len()<u32::MAX as usize,"K output exceeds a single ABI slice");
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);
            continue;
        }
        if n<0 {
            return Err(match detail[0] {
                2=>"JavaScript argument type nests deeper than 32",
                4=>"option element",
                5=>"list element",
                _=>"invalid argument descriptor",
            }.into());
        }
        return Ok(finish(dst,n))
    }
}

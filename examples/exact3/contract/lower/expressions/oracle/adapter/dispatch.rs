    let roster=Stdlib::from_name(name);
    let family=match roster {
        None=>0,Some(Stdlib::Map)=>1,Some(Stdlib::Filter)=>2,Some(Stdlib::SortBy)=>3,
        Some(Stdlib::Length)=>4,Some(Stdlib::First|Stdlib::At)=>5,Some(Stdlib::Concat)=>6,
        Some(Stdlib::Slice)=>7,Some(Stdlib::Flat)=>8,_=>9
    };
    let function=l.fns.get(name);
    let route=cl_ffi::cl_expr_call_kind(name.as_bytes(),u32::try_from(args.len()).expect("projection exceeds u32"),function.is_some(),
        contract_types::strings::is_text_call(name,scope),contract_types::records::is_record_call(name,&l.types.shapes),family).unwrap();
    match route {
        1=>{
            let colon=l.b.str(":");
            exact_plan::collection::composite_key(asm,colon,|asm,i|Ok(compile(l,asm,&args[i],scope,locals)?==Ty::String))?;
            return Ok(Ty::String)
        }
        2=>return crate::tagged_enums::compile_format_id(l,asm,args,span,scope,locals),
        3=>return l.compile_path(asm,args,span,scope,locals),
        4=>return l.text_call(asm,args,span,scope,locals),
        5..=11=>{}
        _=>panic!("invalid call route")
    }

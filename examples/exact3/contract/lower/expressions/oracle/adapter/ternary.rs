    compile(l,asm,c,scope,locals)?;
    let key=e as *const Expr;
    let outer=!l.fn_budget.ternary_types.contains_key(&key);
    let mut want=None;
    let mut types=[Ty::Unknown,Ty::Unknown];
    let mut alt=None;
    let mut end=None;
    let mut phase=0;
    let mut failure=None;
    loop {
        let request=cl_ffi::cl_expr_ternary_step(phase,outer,want.is_some(),failure.is_some()).unwrap();
        match request {
            1=>{
                want=contract_types::infer_recording_ternaries(e,scope,&l.types.shapes,&mut l.fn_budget.ternary_types).ok();
                l.fn_budget.ternary_types.insert(key,want.clone());
            }
            2=>want=l.fn_budget.ternary_types.get(&key).cloned().flatten(),
            3|6=>{
                let i=usize::from(request==6);
                if i==0{
                    alt=Some(asm.label());
                    end=Some(asm.label());
                    asm.jump_if_false(alt.unwrap());
                }else{
                    asm.jump(end.unwrap()).place(alt.unwrap());
                }
                match compile_value(l,asm,[a,b][i],scope,locals,motion){
                    Ok(t)=>types[i]=t,
                    Err(err)=>failure=Some(err),
                }
            }
            4=>crate::tagged_enums::coerce_id(asm,&types[(phase/2-1) as usize],want.as_ref().unwrap()),
            5=>{},
            7=>{asm.place(end.unwrap());}
            8=>l.fn_budget.ternary_types.clear(),
            9=>return Ok(want.unwrap()),
            10=>{l.fn_budget.ternary_types.clear();return Err(failure.unwrap())}
            11=>return Err(failure.unwrap()),
            12=>return Ok(types[0].unify(&types[1]).unwrap_or(Ty::Unknown)),
            _=>panic!("invalid ternary request")
        }
        phase+=1;
    }
}


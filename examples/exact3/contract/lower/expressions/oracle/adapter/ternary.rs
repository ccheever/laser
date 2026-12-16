    compile(l,asm,c,scope,locals)?;
    let cached=visit.and_then(Visit::answer);
    let outer=cached.is_none();
    let mut job=None;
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
                job=Some(CheckedVisits::new(e,scope,&l.types.shapes));
                want=job.as_ref().unwrap().root().answer().unwrap();
            }
            2=>want=cached.clone().unwrap(),
            3|6=>{
                let i=usize::from(request==6);
                if i==0{
                    alt=Some(asm.label());
                    end=Some(asm.label());
                    asm.jump_if_false(alt.unwrap());
                }else{
                    asm.jump(end.unwrap()).place(alt.unwrap());
                }
                let root=job.as_ref().map(CheckedVisits::root).or(visit).unwrap();
                match compile_projected(l,asm,[a,b][i],scope,locals,motion,root.child(i)){
                    Ok(t)=>types[i]=t,
                    Err(err)=>failure=Some(err),
                }
            }
            4=>crate::tagged_enums::coerce_id(asm,&types[(phase/2-1) as usize],want.as_ref().unwrap()),
            5=>{},
            7=>{asm.place(end.unwrap());}
            8=>job.as_mut().unwrap().clear(),
            9=>return Ok(want.unwrap()),
            10=>{job.as_mut().unwrap().clear();return Err(failure.unwrap())}
            11=>return Err(failure.unwrap()),
            12=>return Ok(types[0].unify(&types[1]).unwrap_or(Ty::Unknown)),
            _=>panic!("invalid ternary request")
        }
        phase+=1;
    }
}

    let (mode,name)=match outcome{
        None=>(0,""),
        Some(o)=>(1+u32::from(o.is_mutation),o.name.as_str())
    };
    let resolved=outcome.and_then(|o|crate::attribute_scope::resolve(scope,Some(&o.name),None));
    let (reference,index,inner)=match resolved{
        Some(r)=>(r.kind,r.index as usize,r.inner),
        None=>(u32::MAX,0,None)
    };
    let infer=||crate::attribute_scope::infer(subject,scope,&l.types.shapes).map_err(|e|LowerError{id:e.id,message:e.message,span:e.span});
    let inferred=if outcome.is_none(){Some(infer()?)}else{None};
    let (kind,display)=match &inferred{
        Some(Ty::TaggedEnum(_))=>(1,String::new()),
        Some(Ty::Enum(_))=>(2,String::new()),
        Some(Ty::String)=>(3,String::new()),
        Some(other)=>(0,crate::message_input::display(other,false)),
        None=>(0,String::new())
    };
    let mut dst=vec![0;display.len()+name.len()+512];
    let mut row=[0;2];
    let r=cl_ffi::cl_attributes_subject(mode,reference,kind,inner.is_some(),name.as_bytes(),display.as_bytes(),&mut row,&mut dst).unwrap();
    if r!=0{
        return Err(crate::attribute_projection::error(&dst[..r as u32 as usize],if r>>32==0{span}else{subject.span()}))
    }
    Ok(match row[0]{
        0=>MatchSubject::Resource{index,ok_ty:infer()?,gate:outcome.unwrap().gate.as_deref().cloned()},
        1=>MatchSubject::Mutation{index,ok_ty:if row[1]==1{inner.unwrap().clone()}else{Ty::Unknown}},
        2=>match inferred.unwrap(){Ty::TaggedEnum(name)=>MatchSubject::TaggedEnum{name},_=>unreachable!()},
        3=>MatchSubject::StringEnum,
        _=>unreachable!()
    })
}

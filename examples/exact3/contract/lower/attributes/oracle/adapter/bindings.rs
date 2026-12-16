    let MatchPattern::Variant{variant,bindings,..}=pattern else {return Ok(vec![])};
    let (tag,index,ok_ty,variants)=match kind{
        MatchSubject::Resource{index,ok_ty,..}=>(0,*index,Some(ok_ty),None),
        MatchSubject::Mutation{index,ok_ty}=>(1,*index,Some(ok_ty),None),
        MatchSubject::TaggedEnum{name}=>(2,0,None,l.types.shapes.tagged_enums.get(name)),
        MatchSubject::StringEnum=>(3,0,None,None)
    };
    let mut names=crate::attribute_projection::Stream::new();
    let mut shapes=crate::attribute_projection::Stream::new();
    let mut counts=vec![];
    let opaque=Expr::Ident(String::new(),span);
    for name in bindings{names.push(name,&opaque)}
    for (name,fields) in variants.into_iter().flatten(){
        shapes.push(name,&opaque);
        counts.push(u32::try_from(fields.len()).unwrap());
    }
    let mut dst=vec![0;4*bindings.len()];
    let n=cl_ffi::cl_attributes_bindings(tag,u32::try_from(index).unwrap(),variant.as_bytes(),&names.data,&shapes.data,&counts,&mut dst).unwrap();
    if n==u32::MAX-1{
        crate::expr::field_operand(dst[1] as usize,&bindings[dst[0] as usize],span)?;
        unreachable!()
    }
    Ok(dst[..4*n as usize].chunks_exact(4).map(|p|{
        let i=p[0] as usize;
        let arg=p[2] as usize;
        let (ty,source)=match p[1]{
            0=>(ok_ty.unwrap().clone(),ArmBindingSource::Subject),
            1=>(ok_ty.unwrap().clone(),ArmBindingSource::MutationOk(arg)),
            2=>(Ty::Record("Failure".into()),ArmBindingSource::ResourceFailure(arg)),
            3=>(Ty::Record("Failure".into()),ArmBindingSource::MutationFailure(arg)),
            4=>(variants.unwrap()[p[3] as usize].1[i].1.clone(),ArmBindingSource::EnumField(u16::try_from(arg).unwrap())),
            _=>unreachable!()
        };
        (bindings[i].clone(),ty,source)
    }).collect())
}

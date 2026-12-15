    let (k,index,gate)=match kind{
        MatchSubject::Resource{index,gate,..}=>(0,*index,gate.as_ref()),
        MatchSubject::Mutation{index,..}=>(1,*index,None),
        MatchSubject::TaggedEnum{..}=>(2,0,None),
        MatchSubject::StringEnum=>(3,0,None),
    };
    let (p,v,strings):(u32,&str,&[String])=match pattern{
        MatchPattern::Wildcard=>(0,"",&[]),
        MatchPattern::StrLits(v)=>(1,"",v),
        MatchPattern::Variant{variant,..}=>(2,variant,std::slice::from_ref(variant))
    };
    let mut dst=vec![0;32+5*strings.len()];
    let n=cl_ffi::cl_emit_pattern_cond(k,p,v.as_bytes(),gate.is_some(),strings.len().try_into().unwrap(),&mut dst).unwrap();
    play(l,asm,&dst[..n as usize],index,gate,strings,0,&Ty::Unknown,scope,locals,load_subject)
}

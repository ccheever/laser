    let (kind,index,field)=match source{
        ArmBindingSource::Subject=>(0,0,0),
        ArmBindingSource::MutationOk(i)=>(1,*i,0),
        ArmBindingSource::ResourceFailure(i)=>(2,*i,0),
        ArmBindingSource::MutationFailure(i)=>(3,*i,0),
        ArmBindingSource::EnumField(i)=>(4,0,*i),
    };
    let mut dst=[0;16];
    let n=cl_ffi::cl_emit_arm_binding_value(kind,&mut dst).unwrap();
    play(l,asm,&dst[..n as usize],index,None,&[],field,ty,scope,locals,load_subject)
}

        let params:Vec<u8>=action_param_tys.iter().map(|t|match t{
            Ty::String=>2,Ty::Number=>1,Ty::Option(t) if **t==Ty::String=>3,_=>0
        }).collect();
        dst.resize(event.len()+512,0);
        let r=cl_ffi::cl_handlers_payload(event.as_bytes(),&params,args.len().try_into().unwrap(),&mut dst).unwrap();
        if r!=0{return Err(crate::attribute_projection::error(&dst[..r as usize],a.span))}


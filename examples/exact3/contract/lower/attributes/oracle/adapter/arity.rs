        let record=match action_param_tys.last(){Some(Ty::Record(s))=>s.as_str(),_=>""};
        let params: Vec<_>=action_param_tys.iter().flat_map(|ty| {
            let inner=match ty {Ty::Option(t)=>crate::message_input::tag(t),_=>0};
            [u8::try_from(crate::message_input::tag(ty)).unwrap(),u8::try_from(inner).unwrap()]
        }).collect();
        let mut typed=vec![0;event.len().checked_add(512).unwrap().max(action_param_tys.len())];
        let arity=cl_ffi::cl_handlers_signature(event.as_bytes(),control,record.as_bytes(),&params,
            index(args.len()),&mut typed,&mut dst).unwrap();
        assert_ne!(arity,u64::MAX);
        if arity>1{return Err(crate::attribute_projection::error(&dst[..arity as usize],a.span))}
        if arity==1 {
            let params: Vec<_>=if reply[1]==1{
                self.root.actions[ai].params.iter().map(|p|p.name.clone()).zip(action_param_tys.iter().cloned()).collect()
            }else{
                action_param_tys.iter().enumerate().map(|(i,ty)|(argument_name(i),ty.clone())).collect()
            };
            let (mut rows,facts,pool)=crate::message_input::pack(args,&params,|arg|
                crate::attribute_scope::infer(arg,scope,&self.types.shapes).ok());
            loop {
                let r=cl_ffi::cl_handlers_message(&mut rows,&facts,event.as_bytes(),control,name.as_bytes(),pool.as_bytes(),&mut dst).unwrap();
                if r<=dst.len() as u64{return Err(crate::attribute_projection::error(&dst[..r as usize],a.span))}
                dst.resize(dst.len().checked_mul(2).unwrap(),0);
            }
        }

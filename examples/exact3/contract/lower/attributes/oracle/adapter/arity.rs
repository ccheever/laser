        let (tag,record)=match action_param_tys.last(){
            Some(Ty::Unknown)=>(12,""),
            Some(Ty::Record(s))=>(10,s.as_str()),
            _=>(0,"")
        };
        let params:Vec<u8>=action_param_tys.iter().map(|t|match t{
            Ty::String=>2,Ty::Number=>1,Ty::Option(t) if **t==Ty::String=>3,_=>0
        }).collect();
        let mut typed=vec![0;event.len()+512];
        let arity=cl_ffi::cl_handlers_signature(event.as_bytes(),control,record.as_bytes(),&params,
            index(args.len()),tag,&mut typed,&mut dst).unwrap();
        if arity>1{return Err(crate::attribute_projection::error(&dst[..arity as usize],a.span))}
        if arity==1 {
            let params: Vec<_>=if reply[1]==1{
                self.root.actions[ai].params.iter().map(|p|p.name.clone()).zip(action_param_tys.iter().cloned()).collect()
            }else{
                action_param_tys.iter().enumerate().map(|(i,ty)|(argument_name(i),ty.clone())).collect()
            };
            let inferred:Vec<_>=args.iter().map(|arg|contract_types::infer(arg,scope,&self.types.shapes).ok()).collect();
            let (rows,pool)=crate::message_input::pack(args,&params,&inferred);
            loop {
                let r=cl_ffi::cl_handlers_message(&rows,event.as_bytes(),control,name.as_bytes(),pool.as_bytes(),&mut dst).unwrap();
                if r<=dst.len() as u64{return Err(crate::attribute_projection::error(&dst[..r as usize],a.span))}
                dst.resize(dst.len().checked_mul(2).unwrap(),0);
            }
        }

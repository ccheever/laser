        let (form,name,args):(u32,&str,&[Expr])=match &a.value {
            Expr::Ident(n,_)=>(1,n,&[]),
            Expr::Call(n,args,_)=>(2,n,args),
            _=>(0,"",&[])
        };
        let ai=self.action_names.get(name).copied();
        let ct=&self.types.components[self.components.active_component];
        let prop=ai.and_then(|id|self.components.active_action_prop_types.get(&id).copied());
        let params=prop.and_then(|p|match ct.props.get(p){Some(Ty::Action(Some(v)))=>Some(v),_=>None});
        let id=|v:Option<usize>|v.map(|i|u32::try_from(i).unwrap()).unwrap_or(u32::MAX);
        let mut reply=[0;2];
        dst.resize(name.len()+512,0);
        let r=cl_ffi::cl_handlers_action(name.as_bytes(),form,id(ai),ct.actions.len().try_into().unwrap(),self.root.actions.len().try_into().unwrap(),id(prop),params.is_some(),&mut reply,&mut dst).unwrap();
        if r!=0{return Err(crate::attribute_projection::error(&dst[..r as usize],a.span))}
        let ai=ai.unwrap();
        let action_param_tys:&[Ty]=match reply[0]{0=>&ct.actions[ai],1=>params.unwrap(),_=>unreachable!()};


        let (form,name,args):(u32,&str,&[Expr])=match &a.value {
            Expr::Ident(n,_)=>(1,n,&[]),
            Expr::Call(n,args,_)=>(2,n,args),
            _=>(0,"",&[])
        };
        let ct=&self.types.components[self.components.active_component];
        let index=|i:usize|u32::try_from(i).unwrap();
        let mut names=crate::attribute_projection::Stream::new();
        let mut ids=Vec::new();
        let opaque=Expr::Ident(String::new(),a.span);
        for (&key,&id) in &self.action_names {
            names.push(key,&opaque);
            ids.push(index(id));
        }
        let props:Vec<_>=self.components.active_action_prop_types.iter()
            .flat_map(|(&k,&v)|[index(k),index(v)]).collect();
        let types:Vec<_>=ct.props.iter().map(|t|u8::from(matches!(t,Ty::Action(Some(_))))).collect();
        let mut table=vec![0;4*ids.len()+2];
        let mut reply=[0;4];
        let mut dst=vec![0;event.len()+name.len()+512];
        let present=control.is_some();
        let control=control.unwrap_or("").as_bytes();
        let (text,nodes,_)=crate::attribute_projection::project(&a.value);
        let r=cl_ffi::cl_handlers_dispatch(tag.as_bytes(),event.as_bytes(),control,present,ordinal,
            a.name.as_bytes(),&text,&nodes,name.as_bytes(),form,
            index(ct.actions.len()),index(self.root.actions.len()),&names.data,&ids,&props,&types,
            &mut table,&mut reply,&mut dst).unwrap();
        assert_ne!(r,u64::MAX);
        if r!=0{return Err(crate::attribute_projection::error(&dst[..r as usize],a.span))}
        let ai=reply[2] as usize;
        let action_param_tys:&[Ty]=match reply[0] {
            0=>&ct.actions[ai],
            1=>match &ct.props[reply[3] as usize]{Ty::Action(Some(v))=>v,_=>unreachable!()},
            _=>unreachable!()
        };

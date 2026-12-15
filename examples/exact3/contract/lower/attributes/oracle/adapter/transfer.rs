        let (call,fields):( &str,&[Expr])=match &a.value {
            Expr::Call(name,fields,_)=>(name,fields),
            _=>("",&[])
        };
        let mut state=[0;3];
        let mut step=|stage,key:&str,span| {
            let mut dst=vec![0;key.len()+512];
            let r=cl_ffi::cl_attributes_transfer(stage,key.as_bytes(),&mut state,&mut dst).unwrap();
            if r==0{Ok(state)}else{Err(crate::attribute_projection::error(&dst[..r as usize],span))}
        };
        step(0,call,a.span)?;
        for field in fields {
            let Expr::NamedArg(key,value,span)=field else {
                step(2,"",field.span())?;
                unreachable!()
            };
            let [_,index,list]=step(1,key,*span)?;
            let prop=crate::vocab::TRANSFER_FIELDS[index as usize].1;
            let code = if list==1 {
                let (mut asm, mut depth) = (Asm::new(), locals);
                let ty = expr::compile(self, &mut asm, value, scope, &mut depth)?;
                self.encode_drag_list(key, *span, &ty, &mut asm, &mut depth)?;
                self.b.code(asm)
            } else {
                compile_positional_prop(self, &a.name, value, prop, scope, locals)?
            };
            bindings.push(prop_row(prop,code,a.written));
        }
        step(3,"",a.span)?;
        Ok(())
    }

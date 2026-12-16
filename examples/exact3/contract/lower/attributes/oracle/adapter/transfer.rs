        let (call,fields):(&str,&[Expr])=match &a.value {
            Expr::Call(name,fields,_)=>(name,fields),
            _=>("",&[])
        };
        let mut keys=crate::attribute_projection::Stream::new();
        for field in fields {
            match field {
                Expr::NamedArg(key,_,span)=>keys.push(key,&Expr::Str(String::new(),*span)),
                _=>keys.push("",&Expr::Ident(String::new(),field.span()))
            }
        }
        let mut queue=[0;16];
        let mut dst=vec![0;keys.data.len()+512];
        let r=cl_ffi::cl_attrs_transfer_plan(call.as_bytes(),&keys.data,&mut queue,&mut dst).unwrap();
        assert_ne!(r,u64::MAX);
        let mut codes=Vec::new();
        let compiled=(|| -> Result<(),LowerError> {
            for i in 0..queue[0] as usize {
                let Expr::NamedArg(key,value,span)=&fields[i] else {unreachable!()};
                let prop=crate::vocab::TRANSFER_FIELDS[queue[2+2*i] as usize].1;
                let code=if queue[3+2*i]!=0 {
                    let (mut asm,mut depth)=(Asm::new(),locals);
                    let ty=expr::compile(self,&mut asm,value,scope,&mut depth)?;
                    self.encode_drag_list(key,*span,&ty,&mut asm,&mut depth)?;
                    self.b.code(asm)
                } else {
                    compile_positional_prop(self,&a.name,value,prop,scope,locals)?
                };
                codes.extend([code.offset,code.len]);
            }
            Ok(())
        })();
        let schema=crate::vocab::TRANSFER_FIELDS.map(|(_,id)|id as u32);
        let mut rows=[0;35];
        let count=cl_ffi::cl_attrs_bind_transfer(&queue,&schema,&codes,a.written,&mut rows).unwrap();
        assert_eq!(count as usize,codes.len()/2);
        for row in rows[..count as usize*5].chunks_exact(5) {
            assert_eq!(row[0],0);
            bindings.push(BindingsRow{kind:exact_plan::BindingKind::Prop,id:u16::try_from(row[1]).unwrap(),
                expr:Code{offset:row[2],len:row[3]},written:row[4]!=0});
        }
        compiled?;
        if r==0 {return Ok(())}
        let span=if queue[1]==u32::MAX {a.span}else{fields[queue[1] as usize].span()};
        Err(crate::attribute_projection::error(&dst[..r as usize],span))
    }

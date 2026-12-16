        let (list,item)=match ty {
            Ty::List(t)=>(1,Some(&**t)),
            Ty::BoundedList(t,_)=>(2,Some(&**t)),
            _=>(0,None)
        };
        let element=match item {Some(Ty::String)=>1,Some(Ty::Unknown)=>2,_=>0};
        let mut dst=vec![0;field.len()+64];
        let mut program=[0;10];
        let r=cl_ffi::cl_attrs_drag(field.as_bytes(),list,element,&mut program,&mut dst).unwrap();
        if r!=0{return Err(crate::attribute_projection::error(&dst[..r as usize],span))}
        let base=crate::next_local(depth,span)?;
        crate::next_local(depth,span)?;
        let nl=self.b.str("\n").0;
        let empty=self.b.str("").0;
        attribute_fragment(asm,&program,u32::from(base),nl,empty);
        Ok(())
    }

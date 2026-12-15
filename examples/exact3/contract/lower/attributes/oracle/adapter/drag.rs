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
        let mut end=None;
        let mut base=None;
        for op in program {
            match op {
                b'M'=>{let id=asm.label(); end=Some(id); asm.each_item(exact_plan::Opcode::Map,id);}
                b'B'=>{base=Some(crate::next_local(depth,span)?);}
                b'N'=>{crate::next_local(depth,span)?;}
                b'L'=>{asm.load_local(base.unwrap());}
                b'E'=>{asm.call(exact_plan::Stdlib::EncodeURIComponent);}
                b'n'=>{asm.str(self.b.str("\n"));}
                b'C'=>{asm.simple(exact_plan::Opcode::Concat);}
                b']'=>{asm.place(end.unwrap());}
                b'e'=>{asm.str(self.b.str(""));}
                b'J'=>{asm.call(exact_plan::Stdlib::Join);}
                _=>unreachable!()
            }
        }
        Ok(())
    }

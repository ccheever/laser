            role @ (5 | 6) => {
                let (kind,word)=match &a.value {
                    Expr::Str(s,_) => (1,s.as_str()),
                    Expr::Bool(b,_) => (2+u32::from(*b),""),
                    Expr::Number(..) => (4,""),
                    _ => (0,""),
                };
                let mut dst=vec![0;word.len()+256];
                let r=cl_ffi::cl_attrs_rewrite(role,kind,word.as_bytes(),&mut dst).unwrap();
                let data=&dst[..r as u32 as usize];
                let span=if role==6 {a.span}else{a.value.span()};
                let label=|| String::from_utf8(data.to_vec()).unwrap();
                use exact_kernel_style::PropId::{ToolbarPlacement,Target};
                let (prop,expr)=match r>>32 {
                    0=>return Err(crate::attribute_projection::error(data,span)),
                    5=>(ToolbarPlacement,Expr::Str(label(),span)),
                    6=>(Target,Expr::Str(label(),span)),
                    7=>{
                        let (_,ty)=self.typed_code(&a.value,scope,locals)?;
                        if ty!=Ty::Bool {
                            let ty=crate::message_input::display(&ty,false);
                            let mut message=vec![0;ty.len()+256];
                            let n=cl_ffi::cl_attrs_rewrite(role,5,ty.as_bytes(),&mut message).unwrap();
                            return Err(crate::attribute_projection::error(&message[..n as usize],a.span));
                        }
                        (ToolbarPlacement,Expr::Ternary(Box::new(a.value.clone()),
                            Box::new(Expr::Str(label(),a.span)),Box::new(Expr::Str(String::new(),a.span)),a.span))
                    }
                    _=>unreachable!()
                };
                let (code,_)=self.typed_code(&expr,scope,locals)?;
                bindings.push(prop_row(prop,code,a.written));
                return Ok(());
            }
            _ => {}
        }

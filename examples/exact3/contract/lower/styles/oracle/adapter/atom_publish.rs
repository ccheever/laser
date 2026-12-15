        let mut reply=0;
        let mut compiled=Code::default();
        let mut refusal=None;
        let mut row=[0;5];
        loop {
            let response=cl_ffi::cl_styles_atom_publish(reply,compiled.offset,compiled.len,&mut row).unwrap();
            crate::tags::record("atom_publish");
            let action=response>>32;
            if matches!(action,2|3) {
                assert_eq!(response as u32,1);
                assert_eq!(row[0],0);
                bindings.push(BindingsRow {
                    kind:BindingKind::Prop,
                    id:u16::try_from(row[1]).unwrap(),
                    expr:Code{offset:row[2],len:row[3]},
                    written:row[4]!=0,
                });
            }
            let value=match action {
                1 => {
                    let size=cl_ffi::cl_styles_atom_json_size(&rows).unwrap();
                    crate::tags::record("atom_json_size");
                    assert!(size<u64::from(u32::MAX));
                    let mut dst=vec![0;size as usize];
                    let length=cl_ffi::cl_styles_atom_json(&rows,&mut dst).unwrap();
                    crate::tags::record("atom_json");
                    assert_eq!(length,size);
                    String::from_utf8(dst).unwrap()
                }
                2 => atom_paint(&paint),
                3 => return Ok(()),
                4 => return Err(refusal.unwrap()),
                _=>panic!("invalid atom binding request"),
            };
            match self.typed_code(&Expr::Str(value,attr.span),scope,locals) {
                Ok((code,_))=>{compiled=code;reply=action as u32;}
                Err(error)=>{refusal=Some(error);reply=3;}
            }
        }
    }


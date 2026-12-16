        for (i, part) in parts.iter().enumerate() {
            let (text, carrier) = match part {
                PathPart::Text(s) => (self.b.str(s).0,u32::MAX),
                PathPart::Segment(arg) | PathPart::Query(arg) => {
                    let ty=crate::expr::compile(self,asm,arg,scope,locals)?;
                    let tag=match ty {
                        Ty::String => 1,
                        Ty::Enum(_) => 2,
                        Ty::Id(_,contract_syntax::IdCarrier::String) => 3,
                        _ => 0,
                    };
                    (u32::MAX,tag)
                }
            };
            let mut bytes=[0;6];
            let size=cl_ffi::cl_routes_fragment(pieces,u32::try_from(i).unwrap(),carrier,text,&mut bytes).unwrap();
            assert!(size>0 && size as usize<=bytes.len());
            asm.attribute_append(&bytes[..size as usize]);
        }

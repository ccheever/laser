        for (i, part) in parts.iter().enumerate() {
            let (kind, text, ty) = match part {
                PathPart::Text(s) => {
                    (0, self.b.str(s).0, None)
                }
                PathPart::Segment(arg) => (1, u32::MAX, Some(crate::expr::compile(self,asm,arg,scope,locals)?)),
                PathPart::Query(arg) => (2, u32::MAX, Some(crate::expr::compile(self,asm,arg,scope,locals)?)),
            };
            let carrier = match ty {
                None => u32::MAX,
                Some(Ty::String) => 1,
                Some(Ty::Enum(_)) => 2,
                Some(Ty::Id(_,contract_syntax::IdCarrier::String)) => 3,
                Some(_) => 0,
            };
            let mut bytes=[0;6];
            let size=cl_ffi::cl_routes_fragment(kind,u32::try_from(i).unwrap(),carrier,text,&mut bytes).unwrap();
            assert!(size>0 && size as usize<=bytes.len());
            asm.attribute_append(&bytes[..size as usize]);
        }

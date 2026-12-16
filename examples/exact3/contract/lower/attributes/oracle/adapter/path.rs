        for (i, part) in parts.iter().enumerate() {
            let (kind, ty) = match part {
                PathPart::Text(s) => {
                    asm.str(self.b.str(s));
                    (0, None)
                }
                PathPart::Segment(arg) => (1, Some(crate::expr::compile(self,asm,arg,scope,locals)?)),
                PathPart::Query(arg) => (2, Some(crate::expr::compile(self,asm,arg,scope,locals)?)),
            };
            let carrier = match ty {
                None => u32::MAX,
                Some(Ty::String) => 1,
                Some(Ty::Enum(_)) => 2,
                Some(Ty::Id(_,contract_syntax::IdCarrier::String)) => 3,
                Some(_) => 0,
            };
            let ops=cl_ffi::cl_routes_path(kind,u32::try_from(i).unwrap(),carrier).unwrap();
            assert_ne!(ops,u32::MAX);
            if ops&1!=0 { asm.call(Stdlib::ToString); }
            if ops&2!=0 { asm.call(Stdlib::EncodeRouteSegment); }
            if ops&4!=0 { asm.call(Stdlib::EncodeURIComponent); }
            if ops&8!=0 { asm.simple(Opcode::Concat); }
        }

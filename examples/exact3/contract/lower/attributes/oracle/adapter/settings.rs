            use exact_plan::RoutePresentation as P;
            let fields=Stream::attrs(&row.fields);
            let identifiers=crate::attribute_projection::policy_stream(&row.fields);
            let mut s=[0;9];
            assert!(cl_ffi::cl_routes_settings(row.presentation.as_deref().unwrap_or("").as_bytes(),
                &fields.data,&identifiers.data,row.split,&mut s).unwrap());
            if s[1]!=0 {self.b.route_inspector(id)}
            let detents=match s[2]{
                u32::MAX=>"",
                p=>match &row.fields[fields.offsets.binary_search(&p).unwrap()].value{
                    Expr::Str(v,_)=>v,_=>unreachable!()
                }
            };
            self.b.set_route_presentation(id,[P::Push,P::Sheet,P::FullScreen,P::ModalOnCompact][s[0] as usize],detents);
            if s[3]!=0 {self.b.route_split_bounds(id,s[4],s[5],s[6],s[7]);}
            if s[8]!=0 {self.b.route_window(id,s[8]);}

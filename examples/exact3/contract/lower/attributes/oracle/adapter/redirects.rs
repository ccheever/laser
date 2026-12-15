        let mut map=vec![0;declared.data.len()*2];
        for rd in &routes.redirects {
            let r=cl_ffi::cl_routes_redirect(&declared.data,rd.to_route.as_bytes(),&mut map).unwrap();
            if r==0{continue}
            let target=exact_plan::RoutesId(first+((r>>32) as u32-1));
            self.b.redirect(&rd.from_pattern,target,std::str::from_utf8(&map[..r as u32 as usize]).unwrap(),rd.status);
        }

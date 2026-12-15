        let bytes=self.plan.code(code);
        let mut steps=vec![0;2*bytes.len()];
        let n=crate::vp::k::eval::ce_lower(bytes,&mut steps).unwrap();
        if n>>32!=0 {return None}
        steps.truncate(n as usize*2);
        let ops=steps.chunks_exact(2).flat_map(|s|[(s[0]&255) as u32,s[1] as u32]).collect::<Vec<_>>();
        let fields=self.fields.iter().map(|x|x.map_or(0,|i|i as u32+1)).collect::<Vec<_>>();
        let derives=self.derives[0].iter().map(|x|x.is_some() as u8).collect::<Vec<_>>();
        if !k::web_viewport_accept(&ops,&fields,&derives).unwrap(){return None}

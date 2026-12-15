        let rows:Vec<_>=glyphs.iter().flat_map(|g|[g.cluster,g.id,g.advance.to_bits(),g.x_offset.to_bits()]).collect();
        let mut cursor=[0;9];
        let (cert,font)=self.fonts.face_cert(key.font);
        loop {
            let state=match &cert.safety{FaceSafety::Unsafe=>&[][..],FaceSafety::OpenType{state,..}=>state.as_slice()};
            let op=k::ct_harvest(slice.as_bytes(),base_offset as u32,sp_gid.into(),&rows,&key.raw(),
                &self.word_cache.index,state,&cert.left_overhang,&mut cursor).unwrap();
            match op{
                0=>return false,
                1=>return true,
                2=>{
                    cert.ensure_left_overhangs(font,&[cursor[7] as u16]);
                    if !k::ct_resume(&cert.left_overhang,&mut cursor).unwrap(){continue;}
                }
                3=>(),
                _=>unreachable!()
            }
            let [end,stop,n,_,start,begin,c0,_,_]=cursor;
            let word=&slice[start as usize..end as usize];
            let local=rebased(&glyphs[begin as usize..stop as usize],base_offset as u32+start,true);
            let bits=safety_bits.and_then(|a|a.get(c0 as usize..n.min(a.len() as u32) as usize));
            self.word_cache.insert(key,word,CachedWord{
                glyphs:local.into_boxed_slice(),cluster_count:(n-c0) as u16,
                safe_interior_clusters:extract_safe_interior(bits),concat_safe:true
            });
        }
    }

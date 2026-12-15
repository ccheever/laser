        let mut plan=vec![0;bytes.len()*2];
        let len=k::ct_assembly(bytes,req.target.start as u32,&key.raw(),&self.word_cache.index,&mut plan).unwrap();
        if len==0{return None;}
        let mut glyphs=vec![];
        let mut flags=vec![];
        let mut any=false;
        for part in plan[..len as usize].chunks_exact(2){
            let (source,count,ids):(&[Glyph],usize,&[u16])=match part[0]{
                0=>(std::slice::from_ref(&sp_glyph),1,&[]),
                id=>{let w=&self.word_cache.payload[id as usize-1];(&w.glyphs,w.cluster_count as usize,&w.safe_interior_clusters)}
            };
            let start=flags.len();
            flags.resize(start+count,0);
            let ids:Vec<_>=ids.iter().copied().map(u32::from).collect();
            any|=k::ct_join_bits(&ids,start==0,&mut flags[start..]).unwrap();
            glyphs.extend(rebased(source,part[1],false));
        }
        let safety_bits=(flags.len()>1 && any).then(||flags.into_iter().map(|x|x!=0).collect::<Vec<_>>());

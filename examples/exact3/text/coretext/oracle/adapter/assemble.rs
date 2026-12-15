        let mut plan=vec![0;bytes.len()*2];
        let len=k::ct_assembly(bytes,req.target.start as u32,&key.raw(),&self.word_cache.index,&mut plan).unwrap();
        if len==0{return None;}
        let mut glyphs=vec![];
        let mut flags=vec![];
        let mut any=false;
        let space=pack(std::slice::from_ref(&sp_glyph),1,&[]);
        for part in plan[..len as usize].chunks_exact(2){
            let saved;
            let packet=if part[0]==0{&space}else{saved=self.word_cache.payload.read(&(part[0] as usize),None)?;&saved};
            any|=emit_packet(packet,part[1],true,&mut glyphs,&mut flags)?;
        }
        let safety_bits=k::ct_publish_flags(flags.len() as u32,any).unwrap().then(||flags.into_iter().map(|x|x!=0).collect::<Vec<_>>());

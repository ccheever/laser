        let mut cursor=[0;4];
        let g:Vec<_>=all_glyphs.iter().flat_map(|g|[g.cluster,g.id,g.advance.to_bits(),g.x_offset.to_bits()]).collect();
        {
            let (cert,ct_font)=self.fonts.face_cert(fb_font);
            for i in 0..word_ranges.len(){
                let j=if rtl{word_ranges.len()-1-i}else{i};
                let (batch,orig)=&word_ranges[j];
                let word=&batch_text[batch.clone()];
                let state=match &cert.safety{FaceSafety::Unsafe=>&[][..],FaceSafety::OpenType{state,..}=>state.as_slice()};
                let answer=k::ct_partition(&g,word.as_bytes(),batch.start as u32,sp_gid.into(),rtl,state,&cert.left_overhang,&mut cursor).unwrap();
                let eligible=match answer{
                    0=>return None,
                    1=>continue,
                    2=>false,
                    3=>true,
                    4=>cert.has_zero_left_overhang(ct_font,cursor[3] as u16),
                    _=>unreachable!()
                };
                let mut gs=rebased(&all_glyphs[cursor[1] as usize..cursor[2] as usize],batch.start as u32,true);
                monotone(&mut gs,rtl,|g|&mut g.cluster);
                extracted.push((batch.clone(),orig.clone(),gs,eligible));
            }
        }
        if rtl{extracted.reverse();}
        let g_idx=cursor[0] as usize;

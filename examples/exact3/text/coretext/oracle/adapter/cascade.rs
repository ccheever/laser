        let req_mask=self.fonts.ascii_cmap_mask(requested)?;
        let encode=|f:FontId|(u64::from(f.0)<<32)|u64::from(f.size().to_bits());
        let decode=|v:u64|FontId((v>>32) as u32).at_size(f32::from_bits(v as u32));
        let mut state=[0;9];
        let mut spans=vec![0;2*text.len()];
        let (mut event,mut answer,mut known)=(0,0,false);
        loop{
            event=k::ct_cascade(text.as_bytes(),encode(requested),&req_mask,event,answer,known,&mut state,&mut spans).unwrap();
            let ch=char::from_u32(state[6] as u32)?;
            let face=match event{
                0=>return None,
                1=>break,
                2=>self.cascade_chars.get(&(requested,lang,ch as u32)).copied(),
                3=>self.cascade_scripts.get(&(requested,lang,state[7] as u32-1)).copied().flatten(),
                4=>{known=self.fonts.covers_char(requested,ch);continue;}
                5=>{known=self.fonts.covers_char(decode(state[8]),ch);continue;}
                _=>unreachable!()
            };
            known=face.is_some();
            answer=face.map_or(0,encode);
        }
        spans.truncate(state[3] as usize*2);
        let out:Vec<_>=spans.chunks_exact(2).map(|r|((r[0]>>32) as usize..r[0] as u32 as usize,decode(r[1]))).collect();
        let fb_font=decode(state[1]);
        let rtl_hint=state[2]==2;
        let sp_gid=self.fonts.face_cert(fb_font).0.opentype_safe_space_gid()?;
        let cache_key=WordCacheKey{font:fb_font,lang,level:BidiLevel(u8::from(rtl_hint)),features};
        let mut storage=vec![0;text.len()];
        let mut ranges=vec![0;spans.len()*2];
        let plan=k::ct_misses(text.as_bytes(),&spans,state[1],&cache_key.raw(),&self.word_cache.index,&mut storage,&mut ranges).unwrap();
        if plan==u64::MAX{return None;}
        if plan==0{return Some(out);}
        let is_partial=plan>>48!=0;
        let word_ranges:Vec<_>=ranges[..plan as u16 as usize*4].chunks_exact(4)
            .map(|r|(r[0] as usize..r[1] as usize,r[2] as usize..r[3] as usize)).collect();
        let end=(plan>>16) as u16 as usize;
        let batch_storage=if is_partial{storage.truncate(end);String::from_utf8(storage).unwrap()}else{String::new()};
        let batch_text=if is_partial{batch_storage.as_str()}else{&text[(plan>>32) as usize..end]};
        self.scratch.utf16.fill(batch_text);
        if !is_partial{
            let mut raw:Vec<_>=self.scratch.utf16.units.iter().copied().map(u32::from).collect();
            k::ct_separators(&mut raw,state[5]!=0).unwrap();
            for (unit,x) in self.scratch.utf16.units.iter_mut().zip(raw){*unit=x as u16;}
        }

        #[cfg(any(test,feature="observe"))]
        let (steady,unbounded)=(self.seed==super::Seed::FixedWindows,self.seed==super::Seed::UnboundedKeys);
        #[cfg(not(any(test,feature="observe")))]
        let (steady,unbounded)=(false,false);
        let mut s=[0;9];
        assert!(k::sw_range_start(&mut s,range.limit as u64).unwrap());
        while s[1]!=0{
            let filled={
                let mut files=files.try_borrow_mut().map_err(|_|Refusal::Busy)?;
                sources.iter_mut().try_for_each(|c|c.fill(self,&mut *files,bounds))
            };
            if let Err(refusal)=filled{
                return if self.visit_held(files,&mut held,s[3],visit)?{Err(refusal)}else{Ok(())}
            }
            let mut entries=[None;2+FORMAT_RUNS];
            (entries[0],entries[1])=(live.peek().copied(),frozen.peek().copied());
            for (slot,c) in entries[2..].iter_mut().zip(&sources){*slot=c.entry();}
            #[cfg(any(test,feature="observe"))]
            let row_local;
            #[cfg(any(test,feature="observe"))]
            let entries=if self.seed==super::Seed::RowLocalCandidates{
                row_local=entries.to_vec();
                &row_local[..]
            }else{&entries};
            let mut pick=[0u32;4];
            for (i,&e) in entries.iter().enumerate(){
                let Some((key,value))=e else{continue};
                let best=if pick[0]==0{&[][..]}else{entries[pick[0] as usize-1].unwrap().0};
                assert!(k::sw_scan_offer(&mut pick,i as u32,key,best,value.is_none(),range.reverse).unwrap());
            }
            match k::sw_scan_pick(&pick,false).unwrap(){
                u32::MAX=>break,
                0=>(),
                n=>{
                    let won=n as usize-1;
                    let (key,value)=entries[won].unwrap();
                    let value=value.unwrap();
                    let pointer=won.checked_sub(2).is_some_and(|i|sources[i].pointer());
                    let bytes=if pointer{value_bytes(value)}else{value.len() as u64};
                    let mut more=true;
                    loop{
                        let op=k::sw_range_action(&mut s,key.len() as u64,bytes,pointer,more,steady,unbounded).unwrap();
                        if (op==2 || op==4) && s[8]!=0{held.rows=Vec::new();}
                        match op{
                            0=>break,
                            1|3=>more=self.visit_held(files,&mut held,s[3],visit)?,
                            2=>{
                                held.rows.push((key.to_vec(),value.to_vec(),pointer));
                                (held.bytes,held.keys,held.apart)=(s[5],s[6],s[7] as usize);
                            }
                            4=>more=visit(key,value),
                            5=>return Ok(()),
                            _=>unreachable!()
                        }
                    }
                }
            }
            if pick[1]&1!=0{live.next();}
            if pick[1]&2!=0{frozen.next();}
            for (i,c) in sources.iter_mut().enumerate(){
                if pick[1]&(4<<i)!=0{c.advance_range()}
            }
        }
        self.visit_held(files,&mut held,s[3],visit)?;
        Ok(())

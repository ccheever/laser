        #[cfg(test)]
        let _part = crate::checks::span(crate::checks::Part::Merge);
        #[cfg(test)]
        let budget=if defect==Defect::OversizeSlice{budget.saturating_mul(4)}else{budget};
        #[cfg(test)]
        if defect==Defect::SkipResumedRow && self.written>0 && self.written<self.pending.len(){
            self.cursors[0].advance();
        }
        let stride=RUN_FLUSH_BYTES;
        #[cfg(test)]
        let stride=if defect==Defect::FlushRunAtEnd{usize::MAX}else{stride};
        #[cfg(test)]
        let (whole,repeat)=(defect==Defect::LevelInOneCall,defect==Defect::AsksAtEachFit);
        #[cfg(not(test))]
        let (whole,repeat)=(false,false);
        let stage=match self.stage{Stage::Rows=>0,Stage::Index=>1,Stage::Ready{..}=>2};
        let mut s=[self.offset,self.flushed,stage,self.written as u64,self.rows,self.deletes,
            self.stretch,self.adjacent,self.max_key as u64,u64::from(self.kept),0,0,0,0,0];
        assert!(k::sw_rewrite_begin(&mut s,budget as u64,stride as u64).unwrap());
        self.out.clear();
        self.out.reserve(s[11] as usize);
        let after=self.after.clone();
        let mut edits=frozen.range(Excluded(after.as_slice()),Unbounded).peekable();
        let mut paths:[Path;FORMAT_RUNS]=Default::default();
        loop {
            let at=s[3] as usize;
            let op=k::sw_rewrite_next(&mut s,self.pending.len() as u64,whole).unwrap();
            self.written=s[3] as usize;
            self.offset=s[0];
            if self.written==0 && at==self.pending.len(){self.pending.clear();}
            match op{
                0|4=>break,
                1=>{
                    let pos=self.out.len();
                    self.out.resize(s[14] as usize,0);
                    assert!(k::sw_run_copy(&self.pending,at as u64,&mut self.out[pos..]).unwrap());
                    continue
                }
                2=>(),
                3=>{
                    let page=self.tree.page(self.offset);
                    match k::sw_rewrite_stage(&mut s,false,page.is_some()).unwrap(){
                        2=>self.pending=page.unwrap(),
                        3=>{
                            let (footer,checksum)=self.tree.footer(self.offset,(self.rows,self.deletes),self.max_key,self.last).ok_or(Refusal::Full)?;
                            self.stage=Stage::Ready{checksum};
                            self.pending=footer;
                        }
                        _=>unreachable!()
                    }
                    continue
                }
                5=>return Err(Refusal::Full),
                _=>unreachable!()
            }
            for (cursor,run) in self.cursors.iter_mut().zip(runs){
                if cursor.lacks(){
                    cursor.load(run,files,(Bound::Unbounded,Bound::Unbounded),
                        #[cfg(unix)]
                        crate::run::read_with!(run,read_block,defect),
                        #[cfg(test)]
                        defect)?;
                }
            }
            #[cfg(test)]
            let compare=crate::checks::span(crate::checks::Part::Compare);
            let mut rows=[None;FORMAT_RUNS+1];
            rows[0]=edits.peek().copied();
            for (slot,cursor) in rows[1..].iter_mut().zip(&self.cursors).take(runs.len()){
                *slot=cursor.entry();
            }
            let mut pick=[0u64;4];
            for (i,&row) in rows.iter().enumerate().take(runs.len()+1){
                let Some((key,value))=row else{continue};
                let order=if pick[0]==0{Ordering::Less}else{run::order(key,rows[pick[1] as usize].unwrap().0)};
                assert!(k::sw_rewrite_vote(&mut pick,i as u32,order as i32,value.map_or(0,<[u8]>::len) as u64).unwrap());
                #[cfg(test)]
                if i!=0 && defect==Defect::ComparesEachPass{
                    (0..2).for_each(|_|_=run::order(key,rows[pick[1] as usize].unwrap().0));
                }
            }
            #[cfg(test)]
            drop(compare);
            if pick[0]==0{
                if k::sw_rewrite_stage(&mut s,!self.block.bytes.is_empty(),false).unwrap()==1{self.queue_block()?;}
                self.stage=Stage::Index;
                continue
            }
            let (key,value)=rows[pick[1] as usize].unwrap();
            let hash=pick[2].checked_sub(1).and_then(|i|self.cursors.get(i as usize)).and_then(Cursor::hash);
            #[cfg(test)]
            let hash=hash.filter(|_|defect!=Defect::HashesAtEachWrite);
            #[cfg(test)]
            let value=match (defect,pick[1],value,pick[2]){
                (Defect::KeepDeleted,0,None,i) if i!=0=>rows[i as usize].unwrap().1,
                (Defect::DropFrozen,0,Some(_),0)=>None,
                _=>value
            };
            let mut kept=k::sw_rewrite_check(&mut s,value.is_some(),false,0).unwrap();
            self.kept=false;
            for (run,path) in behind.iter().zip(&mut paths){
                if kept{break}
                #[cfg(test)]
                let _asks=crate::checks::span(crate::checks::Part::Asks);
                #[cfg(test)]
                {self.spared[2]+=1;}
                let before=run.fetched.get();
                let yes=run.may_hold(files,path,key,
                    #[cfg(test)]
                    defect)?;
                let pages=(run.fetched.get()-before) as u64;
                #[cfg(test)]
                let pages=if defect==Defect::AsksUncharged{0}else{pages};
                kept=k::sw_rewrite_check(&mut s,false,yes,pages).unwrap();
            }
            #[cfg(test)]
            let kept=match defect{
                Defect::DropFrozen=>value.is_some() || pick[1]!=0,
                Defect::MergeDropsDelete=>value.is_some(),
                Defect::DeletesKeptToOldest=>value.is_some() || !behind.is_empty(),
                _=>kept
            };
            let op=k::sw_rewrite_row(&mut s,key.len() as u64,value.map_or(0,<[u8]>::len) as u64,
                pick[3],value.is_some(),kept,self.block.fits(key,value),repeat).unwrap();
            self.kept=s[9]!=0;
            match op{
                0=>(),
                1|3=>{
                    self.block.push(key,value,hash,self.wide.as_deref());
                    #[cfg(feature="observe")]
                    if let Some(value)=value{meter::row(key,value);}
                    self.max_key=s[8] as usize;
                    if op==3{return Err(Refusal::Full)}
                    self.rows=s[4];
                    self.deletes=s[5];
                    self.stretch=s[6];
                    self.adjacent=s[7];
                }
                2=>{self.queue_block()?;continue}
                _=>unreachable!()
            }
            #[cfg(test)]
            if value.is_none() && !behind.is_empty(){
                self.spared[0]+=1;
                self.spared[1]+=u64::from(!kept);
            }
            self.after.clear();
            self.after.extend(key);
            for (i,cursor) in self.cursors.iter_mut().enumerate().take(runs.len()){
                if pick[0]&(2<<i)!=0{cursor.advance()}
            }
            if pick[0]&1!=0{edits.next();}
        }
        let mut at=s[0]-s[14];
        let pieces=self.out.len().max(1);
        #[cfg(test)]
        let pieces=if defect==Defect::WritesByBlock{run::BLOCK_BYTES}else{pieces};
        for piece in self.out.chunks(pieces){
            crate::write_span!(Write,piece.len(),files.write(self.file,at,piece)).map_err(file_error)?;
            at+=piece.len() as u64;
        }
        if k::sw_rewrite_sync(&s,self.pending.len() as u64).unwrap(){
            crate::write_span!(Sync,0,files.flush(self.file)).map_err(file_error)?;
            self.flushed=self.offset;
        }
        Ok(())

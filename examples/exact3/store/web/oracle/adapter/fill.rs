        use crate::k;
        let mut s=[0,self.ended as u32,self.range_left as u32];
        let mut reply=0;
        let mut waiting=None;
        loop {
            let pointers=self.open.as_ref().is_some_and(|(_,part,_)|part.values!=0);
            let op=k::sw_fill_next(&mut s,self.open.is_some(),self.cached,bounded,
                !self.resident.is_empty(),pointers,reply).unwrap();
            self.ended=s[1]!=0;
            self.range_left=s[2] as usize;
            reply=0;
            match op{
                0=>return Ok(true),
                1=>{
                    let Some(part)=self.next_part(parts,files,bounds)? else{reply=u32::MAX;continue};
                    let (bound,edge)=if self.reverse{(bounds.0,&part.last)}else{(bounds.1,&part.first)};
                    let (kind,key)=walk_bound(bound);
                    if k::sw_walk_outside(edge,key,kind,self.reverse).unwrap(){
                        reply=u32::MAX;
                        continue
                    }
                    reply=k::sw_walk_open(bounded,bounded && parts.opened.borrow().contains_key(&(part.file,part.offset)),
                        part.length as u64,if bounded{parts.read_room()}else{0},
                        if bounded{parts.header_read(part.file)}else{0}).unwrap();
                    waiting=Some(part);
                }
                2=>{
                    let part=waiting.as_ref().unwrap();
                    reply=u32::from(parts.read_chunk(files,(part.file,part.offset,part.length as u64),&mut self.resident,false)?);
                }
                3=>{
                    let part=waiting.take().unwrap();
                    let loan=(!self.resident.is_empty()).then_some(&self.resident[..]);
                    let run=parts.open_from(files,&part,loan,!bounded)?;
                    let wide=Some(parts.wide.clone());
                    let cursor=Cursor::new(self.reverse,self.cached,[wide.clone(),wide],self.most);
                    self.open=Some((run,part,cursor));
                }
                4=>{
                    let (_,part,cursor)=self.open.as_ref().unwrap();
                    if cursor.lacks(){reply=3}
                    else if let Some((key,_))=cursor.entry(){
                        let within=clamp(bounds,part);
                        let (lower,lo)=walk_bound(within.0);
                        let (upper,hi)=walk_bound(within.1);
                        reply=k::sw_walk_entry(key,lo,hi,lower,upper,self.reverse).unwrap();
                    }
                }
                5..=7=>{
                    let (run,part,cursor)=self.open.as_mut().unwrap();
                    let within=clamp(bounds,part);
                    let mut read=window(files,part,parts,Some(run),self.cached);
                    read.resident=(!self.resident.is_empty()).then_some(&self.resident[..]);
                    match op{
                        5=>{
                            let loaded=cursor.load_forward(run,&mut read,within,&mut self.positioned,||parts.read_room());
                            reply=u32::from(read.settle(loaded)?);
                        }
                        6=>{
                            let loaded=cursor.load(run,&mut read,within,|read,block,source,data,cached|{
                                if read.checked_block(run,block,source.0,|rows,bytes|rows.load(bytes,data))?{return Ok(())}
                                run.read_block(read,block,source,data,cached,
                                    #[cfg(test)]
                                    Defect::None)?;
                                read.parts.blocks.borrow_mut().checked((read.file,read.offset+block.offset),block);
                                Ok(())
                            },
                            #[cfg(test)]
                            Defect::None);
                            read.settle(loaded)?;
                        }
                        _=>{
                            let loaded=cursor.load(run,&mut read,within,crate::run::read_with!(run,read_block,Defect::None),
                                #[cfg(test)]
                                Defect::None);
                            read.settle(loaded)?;
                        }
                    }
                }
                8=>{
                    let (_,part,cursor)=self.open.as_mut().unwrap();
                    reply=cursor.limit_block(clamp(bounds,part)) as u32;
                }
                9=>self.open.as_mut().unwrap().2.advance(),
                10=>{
                    self.open=None;
                    self.resident.clear();
                }
                11=>{
                    let Source::Listed(_,next)=&mut self.source else{unreachable!("a job uses a part list")};
                    let n=k::sw_fill_retry(*next as u32,true,false,self.reverse,false).unwrap();
                    assert_ne!(n,u32::MAX);
                    *next=n as usize;
                    parts.read_stalled.set(true);
                    return Ok(false)
                }
                12=>{
                    parts.read_stalled.set(true);
                    return Ok(false)
                }
                _=>unreachable!()
            }
        }

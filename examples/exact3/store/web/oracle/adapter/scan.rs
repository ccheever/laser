        let (lower,lo)=bound_arg(range.lo);
        let (upper,hi)=bound_arg(range.hi);
        match k::sw_scan_open(lo,hi,lower,upper,range.limit as u64).unwrap(){
            0=>return Ok(()),
            1=>(),
            code @ 11..=12=>return read_key(code-10,lo),
            code @ 21..=22=>return read_key(code-20,hi),
            _=>unreachable!()
        }
        #[cfg(test)]
        if self.defect==crate::checks::Defect::ForwardOnly{range.reverse=false;}
        #[cfg(test)]
        let (past,gap,unmarked)=(self.defect==crate::checks::Defect::RangePastDelete,self.defect==crate::checks::Defect::GapCountsItsRow,self.defect==crate::checks::Defect::RangeMarksNoRun);
        #[cfg(not(test))]
        let (past,gap,unmarked)=(false,false,false);
        let mut live=edits(&self.rows,range).peekable();
        let mut frozen=edits(&self.frozen,range).peekable();
        let wide=self.read_checksums();
        let mut cursors:[Cursor;FORMAT_RUNS]=std::array::from_fn(|_|Cursor::new(range.reverse,true,[wide.clone(),wide.clone()],0));
        let disk=&mut cursors[..self.runs.len().min(FORMAT_RUNS)];
        let mut work=[0;9];
        work[0]=range.limit as u64;
        while work[0]!=0{
            for (run,cursor) in self.runs.iter().zip(disk.iter_mut()){
                loop{
                    let lacks=cursor.lacks();
                    let entry=if lacks{None}else{cursor.entry()};
                    let op=k::sw_scan_fetch(lacks,false,entry.is_some(),entry.map_or(&[][..],|e|e.0),lo,hi,lower,upper).unwrap();
                    if op==1{
                        let mut files=self.files.try_borrow_mut().map_err(|_|Refusal::Busy)?;
                        cursor.load(run,&mut *files,(range.lo,range.hi),
                            #[cfg(unix)] crate::run::read_with!(run,read_block,self.defect),
                            #[cfg(test)] self.defect)?;
                        let loaded=cursor.entry();
                        if k::sw_scan_fetch(false,true,loaded.is_some(),loaded.map_or(&[][..],|e|e.0),lo,hi,lower,upper).unwrap()==0{break}
                    } else if op==0{break}
                    cursor.advance();
                }
            }
            #[cfg(feature="observe")]
            let _part=span(Part::Merge);
            let mut entries=[None;2+FORMAT_RUNS];
            (entries[0],entries[1])=(live.peek().copied(),frozen.peek().copied());
            for (entry,cursor) in entries[2..].iter_mut().zip(disk.iter()){
                *entry=cursor.entry();
            }
            let mut state=[0u32;4];
            for (at,e) in entries.iter().enumerate(){
                let Some((key,value))=*e else{continue};
                let best=if state[0]==0{&[][..]}else{entries[state[0] as usize-1].unwrap().0};
                #[cfg(test)]
                if state[0]!=0{
                    crate::checks::compared();
                    if self.defect==crate::checks::Defect::CompareRangeTwice{let _=order(key,best);}
                }
                #[cfg(feature="observe")]
                let _cmp=(state[0]!=0).then(||span(Part::Compare));
                assert!(k::sw_scan_offer(&mut state,at as u32,key,best,value.is_none(),range.reverse).unwrap());
            }
            let pick=k::sw_scan_pick(&state,past).unwrap();
            let continued=match pick {
                u32::MAX=>break,
                0=>true,
                id=>{
                    #[cfg(feature="observe")]
                    let _part=span(Part::Visitor);
                    let (key,value)=entries[id as usize-1].unwrap();
                    visit(key,value.unwrap())
                }
            };
            let mut adjacent=[0;FORMAT_RUNS];
            for (slot,r) in adjacent.iter_mut().zip(&self.runs){*slot=r.adjacent.get();}
            let mask=k::sw_scan_advance(&state,&mut work,&mut adjacent[..disk.len()],pick!=0,continued,gap,unmarked).unwrap();
            if mask==0{break}
            #[cfg(test)]
            {
                self.stepped.set(self.stepped.get()+work[1] as usize);
                work[1]=0;
            }
            if mask&1!=0 {live.next();}
            if mask&2!=0 {frozen.next();}
            for (i,(cursor,run)) in disk.iter_mut().zip(&self.runs).enumerate(){
                if mask&(4<<i)!=0 {
                    run.adjacent.set(adjacent[i]);
                    cursor.advance();
                }
            }
        }
        Ok(())

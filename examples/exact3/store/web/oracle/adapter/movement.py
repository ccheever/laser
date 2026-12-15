def change_movement(src,forward,replace):
    path=src/"native/runs/hold.rs"
    s=forward(path.read_text(),{
        "takes":"crate::k::sw_hold_take(self.len(),remaining,self.value).unwrap()",
        "charge":"""let mut state=[self.bytes,self.memory,0];
            #[cfg(any(test,feature="observe"))]
            {state[2]=self.pushed;}
            assert!(crate::k::sw_hold_charge(&mut state,bytes,memory).unwrap());
            [self.bytes,self.memory,_]=state;
            #[cfg(any(test,feature="observe"))]
            {self.pushed=state[2];}""",
        "take_front":"""let front=self.writes.front_mut().expect("a held write");
            let mut state=[self.bytes,self.memory,0];
            match crate::k::sw_hold_front(&mut state,front.bytes.len() as u64,take).unwrap(){
                1=>{front.at+=take;front.bytes.drain(..take as usize);},
                2=>{self.writes.pop_front();},
                _=>unreachable!()
            }
            [self.bytes,self.memory,_]=state;""",
        "read_held":"""let writes=self.writes.borrow();
            for w in &writes.writes{
                let from=crate::k::sw_hold_cover(file,w.file,at,w.at,w.bytes.len() as u64,out.len() as u64,w.copy.is_some()).unwrap();
                if from!=u64::MAX{
                    out.copy_from_slice(&w.bytes[from as usize..][..out.len()]);
                    return true
                }
            }
            false"""
    })
    start=s.index('    // Both appends can be cut')
    end=s.index('    queue.push(Write',start)
    s=s[:start]+"""    if let Some(last)=queue.writes.back_mut(){
        let action=crate::k::sw_hold_join(file,last.file,at,last.at,last.len(),length,last.bytes.capacity() as u64,value,last.value,last.copy.is_some()).unwrap();
        if action!=0{
            if action==2{last.bytes.reserve_exact(SLICE as usize-last.bytes.len());}
            last.bytes.extend_from_slice(bytes);
            queue.charge(length,length);
            return
        }
    }
"""+s[end:]
    path.write_text(s)
    path=src/"native/runs/relocate.rs"
    s=forward(path.read_text(),{
        "allocated":"""let known=self.allocations.borrow().get(&f.number).copied().unwrap_or(0);
            crate::k::sw_move_allocated(self.used(f),known).unwrap()""",
        "over":"""let (physical,referenced)=self.space();
            crate::k::sw_move_over(physical,referenced,light).unwrap()""",
        "rest_allowance":"""#[cfg(any(test,feature="observe"))]
            let flat=self.seed==super::Seed::FlatRestAllowance;
            #[cfg(not(any(test,feature="observe")))]
            let flat=false;
            crate::k::sw_move_rest(self.seal,referenced,flat).unwrap()""",
        "least_dead":"""#[cfg(any(test,feature="observe"))]
            let (flat,fullest)=(self.seed==super::Seed::FlatValueTrigger,self.seed==super::Seed::FullestValuesFirst);
            #[cfg(not(any(test,feature="observe")))]
            let (flat,fullest)=(false,false);
            let d=crate::k::sw_move_scale(self.binds(),self.serving,flat,fullest).unwrap();
            (u64::from(d!=1),d)""",
        "values_owed":"""#[cfg(any(test,feature="observe"))]
            let (disabled,flat)=(self.seed==super::Seed::NoCleaning,self.seed==super::Seed::FlatValueTrigger);
            #[cfg(not(any(test,feature="observe")))]
            let (disabled,flat)=(false,false);
            let busy=disabled || self.merging.is_some() || self.cleaning.is_some() || self.value_stalled();
            let (used,referenced)=self.value_totals();
            crate::k::sw_move_owed(used,referenced,self.seal,self.rest_allowance(referenced),busy,self.relocating.is_some(),self.serving,self.binds(),self.candidates().next().is_some(),flat).unwrap()""",
        "candidates":"""let (_,d)=self.least_dead();
            self.files.values().filter(move |f|crate::k::sw_move_candidate(self.used(f),f.referenced,d,f.values).unwrap())""",
        "plan":"""let mut state=[0,0,1,0];
            let stop=self.stop();
            for (length,values) in parts {
                for &value in values{
                    assert!(crate::k::sw_move_step(&mut state,stop,*length,value,false).unwrap());
                }
                assert!(crate::k::sw_move_step(&mut state,stop,*length,0,true).unwrap());
            }
            (state[0],state[2])"""
    })
    path.write_text(s)
    path=src/"native/runs/walk.rs"
    s=replace(path.read_text(),"overlaps","""older.iter().any(|list|{
            let mut state=[0;3];
            let mut found:&[u8]=&[];
            loop {
                let at=crate::k::sw_table_search(&mut state,list.len() as u32,&part.first,found,false).unwrap();
                if at==u32::MAX{break}
                found=&list[at as usize].last;
            }
            list.get(state[1] as usize).is_some_and(|p|crate::k::sw_merge_overlap(&p.first,&part.last).unwrap())
        })""")
    s=s.replace("best.is_none_or(|(least, _)| key < least)","crate::k::sw_merge_first(key,best.map_or(&[][..],|b|b.0),best.is_some()).unwrap()")
    start=s.index("            if key != row.0.as_slice()")
    end=s.index("                let pointer =",start)
    s=s[:start]+"""            let action=crate::k::sw_merge_release(key,&row.0,at+1==from,chain.pointer()).unwrap();
            if action==0{continue}
            if action==2{
"""+s[end:]
    path.write_text(s)

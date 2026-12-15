def change_walk(src,forward,replace):
    path=src/"native/runs/read/chain.rs"
    s=path.read_text()
    start=s.index("                let at = if self.reverse")
    end=s.index("            Source::Table(walk)",start)
    s=s[:start]+"""                let at=crate::k::sw_walk_part(parts.len() as u32,*next as u32,self.reverse).unwrap();
                *next+=1;
                Ok(parts.get(at as usize).cloned())
            }
"""+s[end:]
    start=s.index("                let outside = if self.reverse")
    end=s.index("                    let Source::Listed",start)
    s=s[:start]+"""                let (bound,edge)=if self.reverse{(bounds.0,&part.last)}else{(bounds.1,&part.first)};
                let (kind,key)=walk_bound(bound);
                if crate::k::sw_walk_outside(edge,key,kind,self.reverse).unwrap(){
                    self.ended=true;
                    break;
                }
                let op=crate::k::sw_walk_open(bounded,
                    bounded && parts.opened.borrow().contains_key(&(part.file,part.offset)),
                    part.length as u64,if bounded{parts.read_room()}else{0},
                    if bounded{parts.header_read(part.file)}else{0}).unwrap();
                if op==0 {
                    parts.read_stalled.set(true);
"""+s[end:]
    s=s.replace("if bounded && u64::from(part.length) > super::super::budget::READ_BYTES","if op==2")
    start=s.index("                match cursor.entry()")
    end=s.index("            self.open = None;",start)
    s=s[:start]+"""                if let Some((key,_))=cursor.entry(){
                    let (lower,lo)=walk_bound(within.0);
                    let (upper,hi)=walk_bound(within.1);
                    match crate::k::sw_walk_entry(key,lo,hi,lower,upper,self.reverse).unwrap(){
                        1=>break,
                        2=>{cursor.advance();continue},
                        0=>(),
                        _=>unreachable!()
                    }
                }
            }
"""+s[end:]
    s=s.replace("self.range_left -= 1;","self.range_left=crate::k::sw_walk_advance(self.range_left as u32).unwrap() as usize;")
    s=s.replace("sums.stretch.min(sums.deletes)","crate::k::sw_walk_adjacent(sums.stretch,sums.deletes).unwrap()")
    path.write_text(s+"""
fn walk_bound(b:Bound<&[u8]>)->(u32,&[u8]){
    match b{Bound::Unbounded=>(0,&[]),Bound::Included(k)=>(1,k),Bound::Excluded(k)=>(2,k)}
}
""")
    path=src/"native/runs/write.rs"
    s=path.read_text()
    s=s.replace("    put: bool,","").replace("            put: false,","")
    start=s.index("        match (value, pointer)")
    end=s.index("        Ok(())",start)
    s=s[:start]+"""        let named=match (value,pointer){
            (Some(b),true)=>{
                let named=super::values::Pointer::decode(b)?;
                self.summary.push((named.file,named.length));
                self.block.push_pointer(key,b,hash,Some(&self.wide));
                (named.file,named.length)
            }
            _=>{self.block.push(key,value,hash,Some(&self.wide));(0,0)}
        };
        let p=&mut self.part;
        let mut state=[p.rows,p.deletes,p.stretch,p.leading_deletes,self.run,p.values,p.named,self.max_key as u64];
        if crate::k::sw_writer_row(&mut state,key.len() as u32,value.is_none(),pointer,named.0,named.1).unwrap(){
            p.first=key.to_vec();
        }
        p.last.clear();
        p.last.extend_from_slice(key);
        [p.rows,p.deletes,p.stretch,p.leading_deletes,self.run,p.values,p.named,_]=state;
        self.max_key=state[7] as usize;
"""+s[end:]
    path.write_text(s)
    from pathlib import Path
    here=Path(__file__).parent
    s=forward(s,{
        "place":(here/"place.rs").read_text(),
        "placed":"""let mut state=self.words();
        state[0]=file.into();
        state[1]=at;
        let mut loan=[0;3];
        let mut overflow;
        let names=if self.touched.len()<=loan.len(){&mut loan[..self.touched.len()]}
            else{overflow=vec![0;self.touched.len()];&mut overflow[..]};
        for (out,&(number,_)) in names.iter_mut().zip(&self.touched){*out=number;}
        let index=crate::k::sw_append_done(&mut state,names,cause as u32,length).unwrap() as usize;
        self.restore(state);
        if index==self.touched.len(){self.touched.push((file,self.end));}
        else{self.touched[index].1=self.end;}""",
        "total":"""crate::k::sw_append_total(&self.written,self.apart.as_ref().map_or(0,|a|a.total())).unwrap()""",
        "of":"""let mut used=[self.used as u64];
            let charge=crate::k::sw_append_cost(&mut used,key.len() as u64,value.map_or(0,|v|v.len() as u64)).unwrap();
            self.used=used[0] as usize;
            charge""",
        "start":"""#[cfg(any(test,feature="observe"))]
            let below=self.seed==super::Seed::AppendBelowEnd;
            #[cfg(not(any(test,feature="observe")))]
            let below=false;
            crate::k::sw_append_start(end,below).unwrap()"""
    })
    path.write_text(s+(here/"appends.rs").read_text())
    s=forward(path.read_text(),{
        "reference":(here/"publish_reached.rs").read_text(),
        "adopt":"""self.take_staged(&out.touched,stream);
        let opened=self.streams[stream].open.map_or(0,|f|u64::from(f)+1);
        self.streams[stream].open=crate::k::sw_publish_open(opened,out.file).unwrap().checked_sub(1).map(|v|v as u32);
        for &(file,end) in &out.touched {
            if let Some(f)=self.files.get_mut(&file){ f.end=end; }
            let physical=self.lengths.get_mut().entry(file).or_default();
            *physical=crate::k::sw_publish_end(*physical,end).unwrap();
        }"""
    })
    start=s.index("        let open = open.filter(|f| self.live")
    end=s.index("        let (file, end)",start)
    s=s[:start]+"""        #[cfg(any(test,feature="observe"))]
        let fresh=self.seed==super::Seed::FreshFile;
        #[cfg(not(any(test,feature="observe")))]
        let fresh=false;
        let open=open.filter(|f|crate::k::sw_publish_append(self.live(f),self.used(f),fresh).unwrap());
"""+s[end:]
    s=s.replace("let dead: Vec<u32> = self","let opened=self.streams.map(|s|s.open.map_or(u64::MAX,u64::from));\n        let dead: Vec<u32> = self")
    s=s.replace("f.referenced == 0 && !self.in_use(f.number)","!crate::k::sw_publish_keep(f.referenced,&opened,f.number).unwrap()")
    s=s.replace("!dead.contains(&f.number)","!crate::k::sw_list_moving(&dead,u64::MAX,f.number,false).unwrap()")
    start=s.index("        let all: Vec<u32> = apart")
    end=s.index("        let layout = Layout",start)
    s=s[:start]+"""        let values=apart.iter().map(|t|t.0).collect::<Vec<_>>();
        let parts=out.touched.iter().map(|t|t.0).collect::<Vec<_>>();
        let mut synced=vec![0;parts.len()+values.len()];
        let at=crate::k::sw_publish_sync(&values,&parts,early,late,&mut synced).unwrap() as usize;
        let late=synced.split_off(at);
        self.commit=crate::k::sw_publish_commit(job.frozen,self.frozen_last.is_some(),self.commit,self.frozen_last.unwrap_or(0)).unwrap();
"""+s[end:]
    path.write_text(s)

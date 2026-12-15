from pathlib import Path
here=Path(__file__).parent

def change_holder(src,forward):
    path=src/"native/runs/hold.rs"
    s=forward(path.read_text(),{
        "advance":(here/"advance.rs").read_text(),
        "root":(here/"holder_root.rs").read_text(),
        "paused":"""#[cfg(any(test,feature="observe"))]
            let whole=self.seed==super::Seed::BuiltWhole || self.whole;
            #[cfg(not(any(test,feature="observe")))]
            let whole=false;
            crate::k::sw_holder_paused(self.writes.borrow().bytes(),self.slice_bytes(),self.read_stalled.get(),whole).unwrap()""",
        "stepped":"""let result=self.advance(s);
            #[cfg(any(test,feature="observe"))]
            let keep=self.seed==super::Seed::KeptAfterFull;
            #[cfg(not(any(test,feature="observe")))]
            let keep=false;
            if crate::k::sw_holder_abort(result.is_err(),self.holder.is_some(),keep).unwrap(){
                s.requests.finished.extend(self.discard());
            }
            result"""
    })
    start=s.index('            // A staged spare it first used')
    end=s.index('        self.count_holder(holder.kind, 0);',start)
    s=s[:start]+"""            #[cfg(any(test,feature="observe"))]
            let keep=self.seed==super::Seed::SpareKeptAtDiscard;
            #[cfg(not(any(test,feature="observe")))]
            let keep=false;
            let spare=self.streams.map(|s|s.spares().map(|n|n.map_or(u64::MAX,u64::from)));
            let mut open=self.streams.map(|s|s.open.map_or(u64::MAX,u64::from));
            match crate::k::sw_holder_discard(spare.as_flattened(),&mut open,file,keep).unwrap(){
                0=>(),
                1=>{
                    for stream in &mut self.streams{let _=stream.take(file);}
                    self.lengths.get_mut().remove(&file);
                    self.allocations.get_mut().remove(&file);
                    unnamed.push(file);
                }
                2=>{
                    self.unsynced.insert(file);
                    for (stream,n) in self.streams.iter_mut().zip(open){stream.open=u32::try_from(n).ok();}
                }
                _=>unreachable!()
            }
        }
"""+s[end:]
    path.write_text(s)
    s=forward(s,{"append":(here/"reserve.rs").read_text()})
    start=s.index('        let gained = (write.bytes.len() - have)')
    end=s.index('        Ok(complete)',start)
    s=s[:start]+"""        let after=write.bytes.len() as u64;
        let mut costs=[writes.memory,0];
        #[cfg(any(test,feature="observe"))]
        {costs[1]=writes.pushed;}
        let op=crate::k::sw_reserve_copy(&mut costs,have as u64,after,complete,checksum.is_some()).unwrap();
        if op!=0{
            let write=writes.writes.front_mut().unwrap();
            if op==2{self.check_value(&write.bytes,checksum.unwrap())?;}
            write.copy=None;
        }
        writes.memory=costs[0];
        #[cfg(any(test,feature="observe"))]
        {writes.pushed=costs[1];}
"""+s[end:]
    path.write_text(s)

let h=self.holder.as_ref().expect("a holder");
let mut c=[0,h.step as u64,h.calls,s.written.1,self.read_stalled.get() as u64,0];
let mut wrote=0;
loop{
    let h=self.holder.as_ref().expect("a holder");
    let building=h.building.is_some();
    let files=h.publication.as_ref().map_or(0,|p|p.synced.len() as u32);
    let op=crate::k::sw_holder_drive(&mut c,building,h.publication.is_some(),building && self.paused(),
        !self.writes.borrow().is_empty(),wrote,files).unwrap();
    self.holder.as_mut().unwrap().step=match c[1]{
        0=>Step::Append,1=>Step::Sync,2=>Step::Root,_=>unreachable!()
    };
    match op{
        0=>return Ok(()),
        1=>{self.build(s)?;c[4]=self.read_stalled.get() as u64;}
        2=>{
            let holder=self.holder.take().unwrap();
            self.swap(holder.state);
            self.job_pages.get_mut().clear();
            self.publish_summaries();
            self.count_holder(holder.kind,0);
            return Ok(())
        }
        3=>{
            #[cfg(feature="observe")]
            self.observe_step(Step::Append);
            wrote=self.append(s.files.get_mut())?;
            c[4]=self.read_stalled.get() as u64;
        }
        4=>{
            self.read_stalled.set(c[4]!=0);
            s.written.1=c[3];
            self.holder.as_mut().unwrap().calls=c[2];
            self.count_step(0);
            #[cfg(any(test,feature="observe"))]
            self.count_files();
        }
        5=>{
            #[cfg(feature="observe")]
            self.observe_step(Step::Sync);
        }
        6=>{
            let p=self.holder.as_ref().unwrap().publication.as_ref().unwrap();
            let file=p.synced[c[5] as usize-1];
            crate::write_span!(Sync,0,s.files.get_mut().flush(file)).map_err(file_error)?;
        }
        7=>{self.count_step(1);return Ok(())}
        8=>{
            #[cfg(feature="observe")]
            self.observe_step(Step::Root);
            let holder=self.holder.take().unwrap();
            self.swap(holder.state);
            self.job_pages.get_mut().clear();
            self.count_holder(holder.kind,0);
            self.count_step(2);
            #[cfg(any(test,feature="observe"))]{
                let mut counts=self.counts.get();
                let span=&mut counts.spans[holder.kind as usize-1];
                *span=(*span).max(holder.calls);
                self.counts.set(counts);
            }
            let result=self.root(s,holder.publication.unwrap());
            if result.is_ok(){self.publish_summaries()}else{self.discard_summaries()}
            return result
        }
        _=>unreachable!()
    }
}

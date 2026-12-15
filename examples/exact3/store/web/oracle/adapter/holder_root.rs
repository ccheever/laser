let files=s.files.get_mut();
#[cfg(any(test,feature="observe"))]
if self.seed==super::Seed::UnsyncedTails{self.unsynced.clear()}
let mut c=[0,0,s.slot.into(),s.written.1,self.unstaged as u64];
let mut state=s.state;
let mut retired=None;
let mut dirty=self.unsynced.iter().copied();
loop{
    let op=crate::k::sw_holder_root(&mut c,self.unsynced.len() as u32,p.late.len() as u32,p.dead.len() as u32,retired.is_some()).unwrap();
    let slot=c[2] as u32;
    match op{
        0=>{
            #[cfg(any(test,feature="observe"))]
            self.count_files();
            return Ok(())
        }
        1=>{
            let file=dirty.next().unwrap();
            crate::write_span!(Sync,0,files.flush(file)).map_err(file_error)?;
        }
        2=>{self.unsynced.clear();dirty=self.unsynced.iter().copied();}
        3=>{
            if p.job.frozen{self.frozen_last=None;}
            state=advance(s.state,s.state.epoch,s.state.log)?;
            if p.job.frozen{state.frozen=None;retired=s.state.frozen;}
        }
        4=>manifest::write(files,slot,state)?,
        5=>{
            files.publish_layout(&p.layout,slot).map_err(file_error)?;
            #[cfg(any(test,feature="observe"))]
            if p.left{
                let mut counts=self.counts.get();
                counts.left_publications+=1;
                self.counts.set(counts);
            }
        }
        6=>files.flush(p.late[c[1] as usize-1]).map_err(file_error)?,
        7=>{
            s.state=state;
            s.slot=slot;
            s.written.1=c[3];
            if p.job.frozen{
                s.frozen=Default::default();
                (s.frozen_extent,s.frozen_records)=(0,0);
            }
        }
        8=>{
            let file=p.dead[c[1] as usize-1];
            self.blocks.borrow_mut().retire(file);
            self.allocations.get_mut().remove(&file);
        }
        9=>{
            self.unstaged=c[4]!=0;
            s.requests.finished.extend(retired.into_iter().chain(p.dead.iter().copied()));
        }
        _=>unreachable!()
    }
}

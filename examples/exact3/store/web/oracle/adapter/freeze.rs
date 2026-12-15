        #[cfg(feature="observe")]
        let _span=meter::span(Cause::Freeze,0);
        #[cfg(test)]
        let mode=match self.defect{Defect::FlushIntoSealed=>1,Defect::FreezeWithoutOldFlush=>2,Defect::UnnamedLog=>3,_=>0};
        #[cfg(not(test))]
        let mode=0;
        let mut s=[0;5];
        let mut ready=false;
        let old=self.live();
        let mut state=self.state;
        let mut slot=self.slot;
        let mut header=None;
        loop {
            let from=self.merge.as_ref().map_or(u32::MAX,|m|m.job.from as u32);
            let op=k::sw_freeze_step(&mut s,self.ahead,job.to as u32,from,self.log.end,self.log.number,self.log.through,ready,mode).unwrap();
            let file=s[1] as u32;
            match op{
                0=>return Err(Refusal::Full),
                1=>self.abandon(),
                2=>{
                    let short=self.short()?;
                    #[cfg(test)]
                    let short=short.filter(|_|self.defect!=Defect::FreezeWithoutRoom);
                    if let Some(short)=short{return Ok(short)}
                }
                3=>{
                    state=super::Manifest{next:s[2] as u32,frozen:Some(old),..advance(self.state,self.state.epoch,Some(file))?};
                    required_writer(self.files.get_mut(),self.state,
                        #[cfg(test)]
                        self.defect)?;
                    ready=file_ready(self.files.get_mut(),file,
                        #[cfg(test)]
                        self.defect)?;
                    #[cfg(test)]
                    if ready && self.defect==Defect::StallFreeze && self.prepared_cut.replace(self.log.number)!=Some(self.log.number){
                        return Ok(Slice::More)
                    }
                }
                4=>crate::write_span!(Sync,0,self.files.get_mut().flush(old)).map_err(file_error)?,
                5=>{
                    header=Some(log::initialize(self.files.get_mut(),file,self.state.epoch,self.log.number)?);
                    #[cfg(test)]
                    if self.defect==Defect::TwoFlushSlice{self.files.get_mut().flush(file).map_err(file_error)?;}
                }
                6=>slot=publish(self.files.get_mut(),self.slot,state,
                    #[cfg(test)]
                    self.defect)?,
                7=>{
                    self.written.1+=s[4];
                    #[cfg(feature="observe")]
                    let pressure=self.pressed;
                    self.pressed=false;
                    self.frozen=std::mem::take(&mut self.rows);
                    self.frozen_extent=s[3];
                    self.frozen_records=self.log.record_bytes;
                    self.state=state;
                    self.slot=slot;
                    self.log=header.unwrap();
                    self.ahead=file+1;
                    #[cfg(feature="observe")]
                    self.observe_job(job,pressure);
                    self.begin(self.log.number,job);
                    return Ok(Slice::More)
                }
                8=>return Ok(Slice::Waiting),
                _=>unreachable!()
            }
        }

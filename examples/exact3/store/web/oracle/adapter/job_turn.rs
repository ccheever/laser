        let job=if flush{&mut self.rewrite}else{&mut self.merge};
        let mut s=[0;5];
        let mut ready=false;
        let mut op=k::sw_job_turn(&mut s,job.is_some(),job.as_ref().is_some_and(|r|r.ready().is_some()),
            ready,job.as_ref().map_or(0,|r|r.job.from as u64),job.as_ref().map_or(0,|r|r.job.to as u64),
            job.as_ref().map_or(0,|r|r.offset)).unwrap();
        if op==0{return Ok(Slice::Idle)}
        let r=job.as_mut().unwrap();
        #[cfg(feature="observe")]
        let _job=meter::job(r.file);
        #[cfg(feature="observe")]
        let _span=meter::span(Cause::Job,0);
        if op==1{
            let file=r.ready().unwrap();
            self.publish_run(flush,file)?;
            return Ok(Slice::More)
        }
        let files=self.files.get_mut();
        loop{
            match op{
                2=>ready=file_ready(files,r.file,
                    #[cfg(test)]
                    self.defect)?,
                3=>return Ok(Slice::Waiting),
                4=>required_writer(files,self.state,
                    #[cfg(test)]
                    self.defect)?,
                5=>{
                    let (inputs,older)=(&self.runs[s[1] as usize..s[2] as usize],&self.runs[s[2] as usize..]);
                    #[cfg(test)]
                    let moved=self.runs.first().is_some_and(|run|run.file.number>r.file);
                    #[cfg(test)]
                    let older=super::checks::asked(self.defect,older,moved);
                    let empty=Rows::default();
                    r.slice(files,(inputs,older),if flush{&self.frozen}else{&empty},self.options.slice_bytes,
                        #[cfg(test)]
                        self.defect)?;
                }
                6=>{
                    self.written.1+=s[4];
                    #[cfg(test)]
                    if self.defect==Defect::EarlyReclaim && r.ready().is_some(){
                        self.requests.finished.extend(self.state.frozen.into_iter().chain(self.state.runs().map(|r|r.number)));
                    }
                    return Ok(Slice::More)
                }
                _=>unreachable!()
            }
            op=k::sw_job_turn(&mut s,true,false,ready,0,0,r.offset).unwrap();
        }

        let mut s=[0;2];
        let (mut flush,mut merge)=(None,None);
        #[cfg(test)]
        let (early,block,stale)=(self.defect==Defect::FreezeBeforeWritten,
            self.defect==Defect::MergeBlocksFlush,self.defect==Defect::RoutesOnStaleFigure);
        #[cfg(not(test))]
        let (early,block,stale)=(false,false,false);
        let work=!force && self.owes_work();
        let written=!early && self.merge.as_ref().is_some_and(|m|m.ready().is_some());
        let owed=self.owed();
        loop {
            match k::sw_mt_action(&mut s,force,work,self.retired.is_some(),
                self.rewrite.is_some(),self.merge.is_some(),written,owed,block,
                flush.is_some(),merge.is_some(),self.ahead).unwrap(){
                0=>{self.pressed=false;return Ok(Slice::Idle)}
                1=>{
                    let finished=self.retired.take().unwrap();
                    self.prune_finished(finished.iter().flatten().count())?;
                    self.requests.finished.extend(finished.into_iter().flatten());
                    return Ok(if self.owes_work(){Slice::More}else{Slice::Idle})
                }
                2=>return self.job_step(false),
                3=>return self.job_step(true),
                4=>(flush,merge)=self.routed(s[1]!=0),
                5=>{
                    self.begins()?;
                    let fresh=self.routed(s[1]!=0);
                    if !stale{flush=fresh.0}
                    merge=fresh.1;
                }
                6=>return self.freeze_step(flush.unwrap()),
                7=>self.abandon(),
                8=>if let Some(short)=self.short()?{return Ok(short)},
                9=>{
                    let job=merge.unwrap();
                    #[cfg(feature="observe")]
                    self.observe_job(job,self.pressed);
                    self.begin(self.runs[job.from].last,job);
                    return Ok(Slice::More)
                }
                10=>return Err(Refusal::Full),
                11=>return Ok(Slice::Idle),
                _=>unreachable!()
            }
        }

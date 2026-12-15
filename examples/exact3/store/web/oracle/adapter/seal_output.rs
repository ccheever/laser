        let (slot,other)=if flush{(&mut self.rewrite,&mut self.merge)}else{(&mut self.merge,&mut self.rewrite)};
        let Some(rewrite)=slot else{return Ok(())};
        let job=rewrite.job;
        let mut old=[[0u64;5];FORMAT_RUNS];
        for (i,d) in old.iter_mut().enumerate(){
            if let Some(f)=self.state.runs[i]{*d=[f.number as u64,f.length,f.checksum as u64,0,0];}
            if let Some(r)=self.runs.get(i){
                d[3]=r.adjacent.get();
                d[4]=r.counted;
            }
        }
        let mut s=[self.state.next as u64,self.state.first,self.state.frozen.unwrap_or(0) as u64,
            job.from as u64,job.to as u64,other.as_ref().map_or(0,|r|r.job.from as u64),
            other.as_ref().map_or(0,|r|r.job.to as u64),file.number as u64,file.length,
            file.checksum as u64,rewrite.last,rewrite.flushed,rewrite.adjacent,rewrite.deletes,0];
        let mut dest=[[0;3];FORMAT_RUNS];
        let mut dead=[[0;2];FORMAT_RUNS+1];
        dead[FORMAT_RUNS][1]=self.frozen_extent;
        #[cfg(test)]
        let mode=match self.defect{
            Defect::ShiftsByOne=>1,Defect::InheritsCount=>2,Defect::WriterCountsNoStretch=>3,Defect::FigureUncapped=>4,_=>0
        };
        #[cfg(not(test))]
        let mode=0;
        let op=k::sw_seal_output(&mut s,old.as_flattened(),dest.as_flattened_mut(),dead.as_flattened_mut(),
            job.frozen,other.is_some(),mode).unwrap();
        if op==0{return Err(Refusal::Full)}
        let state=super::Manifest{
            next:s[0] as u32,first:s[1],frozen:(s[2]!=0).then_some(s[2] as u32),
            runs:dest.map(|d|(d[0]!=0).then_some(run::File{number:d[0] as u32,length:d[1],checksum:d[2] as u32})),
            ..advance(self.state,self.state.epoch,self.state.log)?
        };
        let files=self.files.get_mut();
        required_writer(files,self.state,
            #[cfg(test)]
            self.defect)?;
        if op==1{
            #[cfg(test)]
            let skip=self.defect==Defect::RunBeforeFlush ||
                (self.defect==Defect::PublishUnflushed && files.flush(file.number).is_err());
            #[cfg(not(test))]
            let skip=false;
            if !skip{crate::write_span!(Sync,0,files.flush(file.number)).map_err(file_error)?;}
            rewrite.flushed=s[11];
            return Ok(())
        }
        assert_eq!(op,2);
        let slot_file=publish(files,self.slot,state,
            #[cfg(test)]
            self.defect)?;
        #[cfg(feature="observe")]
        meter::published(file.number,file.length);
        self.written.1+=super::manifest::MAX_BYTES as u64;
        let rewrite=slot.take().unwrap();
        if let Some(r)=other.as_mut(){
            r.job.from=s[5] as usize;
            r.job.to=s[6] as usize;
        }
        #[cfg(test)]
        (0..3).for_each(|i|self.spared[i]+=rewrite.spared[i]);
        let shape=(rewrite.max_key,rewrite.last,rewrite.deletes,rewrite.rows);
        let mut run=rewrite.tree.run(file,shape,self.options.index_cache_bytes);
        run.counted=s[12];
        run.adjacent.set(s[14]);
        if job.frozen{
            self.frozen=Rows::default();
            self.frozen_extent=0;
            self.frozen_records=0;
        }
        drop(self.runs.splice(s[3] as usize..s[4] as usize,[run]));
        for &[number,length] in dead[FORMAT_RUNS..].iter().chain(&dead[..FORMAT_RUNS]){
            if number!=0{self.quota.retire(number as u32,length)}
        }
        self.retired=Some(dead.map(|d|(d[0]!=0).then_some(d[0] as u32)));
        self.state=state;
        self.slot=slot_file;
        self.share_cache();
        self.ask();
        Ok(())

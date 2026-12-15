from pathlib import Path


def maintenance(text,forward):
    return forward(text,{
        "slice":Path(__file__).with_name("rewrite.rs").read_text(),
        "ready":"""let Stage::Ready{checksum}=self.stage else{return None};
            k::sw_rewrite_ready(2,self.written as u64,self.pending.len() as u64).unwrap().then_some(run::File{number:self.file,length:self.offset,checksum})""",
        "step":Path(__file__).with_name("maintenance_step.rs").read_text(),
        "prune_finished":"""let files=self.files.get_mut();
            let finished=&mut self.requests.finished;
            let mut s=[0;11];
            s[0]=self.finished_cursor as u32;
            let mut absent=false;
            loop {
                let i=k::sw_mt_probe(&mut s,finished.len() as u32,retired as u32,absent).unwrap();
                if i==u32::MAX{break}
                absent=super::space::present_length(files,finished[i as usize])?.is_none();
            }
            let n=k::sw_mt_remove(&mut s,finished).unwrap() as usize;
            for &file in finished[n..].iter().rev(){self.quota.forget_removed(file)}
            finished.truncate(n);
            self.finished_cursor=s[0] as usize;
            Ok(())""",
        "short":"""let now=self.charge(self.log.end,0,0,false)[0];
            #[cfg(test)]
            let mut asked=self.defect!=Defect::BeginsUnasked;
            #[cfg(not(test))]
            let mut asked=true;
            let fits=self.fits([now,0],&mut asked)?;
            Ok(match k::sw_mt_short(fits,self.awaits_removal(now)).unwrap(){
                0=>None,2=>Some(Slice::Waiting),3=>Some(Slice::Full),_=>unreachable!()
            })""",
        "ask":"""let mut out=[0;4];
            let n=k::sw_mt_ask(&mut out,self.rewrite.as_ref().map_or(0,|r|r.file),
                self.merge.as_ref().map_or(0,|r|r.file),self.ahead).unwrap();
            self.requests.needed=out[..n as usize].to_vec()""",
        "file_ready":"""#[cfg(test)]
            if defect==Defect::InventoryReadiness{return Ok(files.present().contains(&file))}
            let result=files.len(file);
            let (code,n)=match &result {
                Ok(n)=>(0,*n),
                Err(exact_store_files::Refusal::NotFound)=>(1,0),
                Err(_)=>(2,0)
            };
            match crate::k::sw_extent_ready(code,n).unwrap(){
                0=>Ok(false),
                1=>Ok(true),
                2=>Err(damage("a requested new file is not empty")),
                _=>Err(file_error(result.unwrap_err()))
            }""",
    })

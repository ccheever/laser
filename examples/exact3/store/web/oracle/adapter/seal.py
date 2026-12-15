from pathlib import Path


def seal(text,forward):
    here=Path(__file__).parent
    return forward(text,{
        "freeze_step":(here/"freeze.rs").read_text(),
        "publish_run":(here/"seal_output.rs").read_text(),
        "begin":"""#[cfg(not(test))]
            let (wide,individual)=([true;2],false);
            #[cfg(test)]
            let (wide,individual)=([Defect::BlocksByteAStep,Defect::PagesByteAStep].map(|d|self.defect!=d),self.defect==Defect::ReadsByBlock);
            let mut s=[0;4];
            assert!(k::sw_seal_begin(&mut s,self.projected_runs()[..self.runs.len()].as_flattened(),
                job.from as u32,job.to as u32,self.ahead,self.options.slice_bytes as u64,self.frozen_extent,
                self.rows.longest.max(self.frozen.longest) as u64,individual).unwrap());
            let mut r=Rewrite::new(s[0] as u32,last,job,wide,s[2] as usize);
            r.reserve=s[3];
            self.ahead=s[1] as u32;
            *(if job.frozen{&mut self.rewrite}else{&mut self.merge})=Some(r);
            #[cfg(test)]
            {self.plan=None;}
            self.ask()""",
        "observe_job":"""let inputs=&self.runs[job.from..job.to];
            let mut levels=[0;FORMAT_RUNS];
            for (p,r) in levels.iter_mut().zip(inputs){*p=self.level(r) as u32}
            let i=k::sw_seal_reason(&levels[..inputs.len()],pressure,job.frozen,self.runs.len() as u32,self.options.list_runs as u32).unwrap();
            let reason=["space","memtable","run-limit","join","deletes","level"][i as usize];
            meter::begin(self.ahead,reason,inputs.iter().map(|r|r.file.length),if job.frozen{self.frozen_records}else{0});""",
    })

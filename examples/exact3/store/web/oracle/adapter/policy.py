from pathlib import Path


def change_policy(src,forward):
    path=src/"maintenance.rs"
    text=path.read_text()
    text=text[:text.index("    /// The leading runs of the newest level")]+text[text.index("    /// The runs a flush takes"):]
    text=forward(text,{
        "level":"k::sw_level(run.file.length,self.options.level_bytes,self.options.level_ratio.get()).unwrap() as u8",
        "place":"""let i=k::sw_place(self.projected_runs()[..self.runs.len()].as_flattened(),&self.policy()).unwrap();
            (i!=u32::MAX).then_some(i as usize)""",
        "job_bound":"""k::sw_job_bound(self.projected_runs()[..self.runs.len()].as_flattened(),job.from as u32,job.to as u32,log,self.rows.longest.max(self.frozen.longest) as u64).unwrap()""",
        "merge_job":"""let mut job=[0;2];
            k::sw_merge_job(self.projected_runs()[..self.runs.len()].as_flattened(),&self.policy(),&self.quota.state,&mut job).unwrap().then(||projected(false,job))""",
        "flush_job":"""let mut job=[0;2];
            k::sw_flush_job(self.projected_runs()[..self.runs.len()].as_flattened(),&self.policy(),&self.quota.state,self.pressed,&mut job).unwrap().then(||projected(true,job))""",
        "routed":"""let (mut flush,mut merge)=([0;2],[0;2]);
            let mask=k::sw_routed(self.projected_runs()[..self.runs.len()].as_flattened(),&self.policy(),&self.quota.state,self.pressed,owed,&mut flush,&mut merge).unwrap();
            ((mask&1!=0).then(||projected(true,flush)),(mask&2!=0).then(||projected(false,merge)))""",
        "freeze_due":"""let o=&self.options;
            #[cfg(test)]
            let (mode,runs)=match self.defect{
                Defect::PaddedTrigger=>(1,0),
                Defect::LateExtentRewrite=>(2,0),
                Defect::RewriteTooSoon=>(3,0),
                Defect::FreezeByRun=>(4,self.runs.iter().map(|r|r.file.length).sum()),
                _=>(0,0),
            };
            #[cfg(not(test))]
            let (mode,runs)=(0,0);
            k::sw_freeze_due(self.log.end,self.log.record_bytes,self.rows.entries,o.freeze_bytes,o.freeze_entries,o.freeze_extent,o.backpressure_bytes,runs,mode).unwrap()""",
        "uncompacted":"k::sw_uncompacted(self.log.end,self.frozen_extent).unwrap()",
        "replay":"""let mut totals=[0;2];
            assert!(k::sw_replay_totals(self.log.record_bytes,self.frozen_records,self.rows.entries,self.frozen.entries,&mut totals).unwrap());
            (totals[0],totals[1])""",
        "replay_over":"""let (held,count)=self.replay();
            #[cfg(test)]
            let extent=self.defect==Defect::ReplayByExtent;
            #[cfg(not(test))]
            let extent=false;
            k::sw_replay_over(held,count,bytes,entries,self.options.replay_bytes,self.options.replay_entries,extent).unwrap()""",
        "owes_work":"""#[cfg(test)]
            if self.plan.is_some(){return true}
            k::sw_owes_work(self.rewrite.is_some(),self.merge.is_some(),self.retired.is_some(),self.freeze_due(),self.pressed,
                  self.merge_job().is_some(),self.log.end,self.runs.len() as u32).unwrap()""",
        "upcoming":"""let mut files=[0;2];
            let n=k::sw_upcoming(ahead,&mut files).unwrap();
            files[..n as usize].to_vec()""",
        "share_cache":"""let mut limits=[0;7];
            #[cfg(test)]
            let whole=self.defect==Defect::CachePerRun;
            #[cfg(not(test))]
            let whole=false;
            assert!(k::sw_share_cache(self.options.index_cache_bytes as u64,self.read_checksum_bytes() as u64,self.projected_runs()[..self.runs.len()].as_flattened(),whole,&mut limits).unwrap());
            for (run,limit) in self.runs.iter().zip(limits){run.keep(limit as usize);}""",
    })
    from adapter.maintenance import maintenance
    text=maintenance(text,forward)
    from adapter.seal import seal
    text=seal(text,forward)
    from adapter.turn import turn
    text=turn(text,forward)
    path.write_text(text+"\n"+Path(__file__).with_name("policy.rs").read_text())

from pathlib import Path
here=Path(__file__).parent

def change_worker(src,forward):
    path=src/"native/runs/mod.rs"
    requests=(here/"requests.rs").read_text()
    requests=requests[requests.index("let mut state="):].replace("self.runs","parts.list").replace("self.memory_row(keys[position])","memory_row(&self.store,keys[position])")
    requests=requests.replace("6=>sort", "6=>crate::reads::sort").replace("self.run_points(&mut requests,&mut answers)?", """{
            let mut files=self.store.files.try_borrow_mut().map_err(|_|Refusal::Busy)?;
            parts.points(&mut *files,&mut requests,&mut answers)?;
        }""").replace("self.get_row(key)","self.get(key)").replace("read_key(","crate::reads::read_key(")
    s=forward(path.read_text(),{
        "owes":"""let s=&self.store;
            let frozen=s.state.frozen.is_some();
            crate::k::sw_worker_owed(frozen,parts.holding(),s.freeze_due(),s.pressed,
                !s.requests.finished.is_empty(),parts.merge_job(&s.options).is_some(),parts.tails.is_some(),
                parts.staging_due(frozen),parts.values_owed(),parts.cleaning_owed(),s.log.end).unwrap()""",
        "flush_records":"""let s=&self.store;
            let n=crate::k::sw_worker_records(s.frozen_records,s.log.record_bytes,s.options.freeze_bytes).unwrap();
            (n!=0).then_some(n)""",
        "slice":(here/"worker.rs").read_text(),
        "memory":"""let mut phase=0;
            let mut found=None;
            loop {
                phase=crate::k::sw_read_memory(phase,found.is_some(),false).unwrap();
                found=match phase{
                    0=>return None,
                    1=>store.rows.get(key),
                    2=>store.frozen.get(key),
                    3=>return found,
                    _=>unreachable!()
                }
            }""",
        "get":"""let Some(parts)=&self.parts else{return self.store.get(key)};
            crate::reads::read_key(crate::k::sw_read_validate(key).unwrap(),key)?;
            let found=memory(&self.store,key);
            match crate::k::sw_single(found.is_some(),found.flatten().is_some(),false).unwrap(){
                0=>Ok(None),
                1=>Ok(Some(found.flatten().unwrap().to_vec())),
                _=>{
                    let mut files=self.store.files.try_borrow_mut().map_err(|_|Refusal::Busy)?;
                    parts.get(&mut *files,key)
                }
            }""",
        "get_many":"""let Some(parts)=&self.parts else{return self.store.get_many(keys)};
            use crate::k;
            #[cfg(any(test,feature="observe"))]
            let individual=parts.seed==Seed::ScalarGather;
            #[cfg(not(any(test,feature="observe")))]
            let individual=false;
            let memory_row=memory;
        """+requests
    })
    path.write_text(s)
    path=src/"reads.rs"
    path.write_text(path.read_text().replace("fn read_key(","pub(crate) fn read_key("))

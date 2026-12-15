from pathlib import Path

def change_clean(src,forward,replace):
    path=src/"native/runs/clean.rs"
    s=forward(path.read_text(),{
        "cleaning_bytes":"crate::k::sw_clean_bytes(&self.reclaim_state()).unwrap()",
        "reaches":"""let io=PageIo{parts:self,files,out:None};
            let refs=Table::new(io).pages(root)?;
            let mut numbers=[0;32];
            for group in refs.chunks(numbers.len()){
                for (n,r) in numbers.iter_mut().zip(group){*n=r.file;}
                if crate::k::sw_clean_reaches(&numbers[..group.len()],file).unwrap(){return Ok(true)}
            }
            Ok(false)""",
        "moves_pages":"""#[cfg(any(test,feature="observe"))]
            let parts_only=self.seed==super::Seed::PartsOnly;
            #[cfg(not(any(test,feature="observe")))]
            let parts_only=false;
            crate::k::sw_clean_moving(1,parts_only).unwrap()!=0""",
        "emptying":"""let victim=self.cleaning.map_or(0,|c|u64::from(c.0)+1);
            crate::k::sw_clean_moving(victim,false).unwrap().checked_sub(1).map(|id|id as u32)""",
        "clean":Path(__file__).with_name("cleaning.rs").read_text(),
        "note_copy":"""#[cfg(any(test,feature="observe"))] {
            let mut counts=self.counts.get();
            assert!(crate::k::sw_clean_peak(&mut counts.held,_rows,_bytes).unwrap());
            self.counts.set(counts);
        }""",
        "count_cleaning":"""#[cfg(any(test,feature="observe"))] {
            let mut counts=self.counts.get();
            let mut c=[counts.cleaned,counts.cleanings,counts.emptied,counts.slices,counts.largest];
            assert!(crate::k::sw_clean_progress(&mut c,_written,_emptied).unwrap());
            [counts.cleaned,counts.cleanings,counts.emptied,counts.slices,counts.largest]=c;
            self.counts.set(counts);
        }""",
        "totals":"let state=self.reclaim_state(); (state[0],state[1])",
        "victim":"self.reclaim_state()[2].checked_sub(1).map(|id|id as u32)",
        "cleaning_owed":"""#[cfg(any(test,feature="observe"))]
            let disabled=self.seed==super::Seed::NoCleaning;
            #[cfg(not(any(test,feature="observe")))]
            let disabled=false;
            crate::k::sw_clean_due(&self.reclaim_state(),self.seal,self.stalled,self.merging.is_some(),self.relocating.is_some(),disabled).unwrap()"""
    })
    s=s.replace("use std::collections::BTreeMap;", "")
    s=s.replace("f.end.max(physical).saturating_sub(crate::format::UNIT)","crate::k::sw_clean_used(f.end,physical).unwrap()")
    path.write_text(s+"""
impl Parts{
    fn reclaim_state(&self)->[u64;7]{
        let mut state=[0;7];
        #[cfg(any(test,feature="observe"))]
        let dense=self.seed==super::Seed::DensestFirst;
        #[cfg(not(any(test,feature="observe")))]
        let dense=false;
        for f in self.files.values(){
            assert!(crate::k::sw_clean_visit(&mut state,f.number,self.used(f),self.live(f),f.values,
                self.cleaning.is_some_and(|c|c.0==f.number),self.in_use(f.number),dense).unwrap());
        }
        state
    }
}
""")
    path=src/"native/runs/slice.rs"
    s=forward(path.read_text(),{
        "straddling":"""let at=walk_through(list.len(),boundary,|i|&list[i].first);
            let p=list.get(at.checked_sub(1)?)?;
            crate::k::sw_slice_crosses(&p.last,boundary).unwrap().then_some(p)""",
        "stop":"""#[cfg(any(test,feature="observe"))]
            let (size,entire)=(self.slice,self.seed==super::Seed::PublishAtEnd);
            #[cfg(not(any(test,feature="observe")))]
            let (size,entire)=(0,false);
            crate::k::sw_slice_stop(self.seal,size,entire).unwrap()"""
    })
    s=s.replace("(m.frozen, m.from, m.to) == (job.frozen, job.from, job.to)","crate::k::sw_slice_resume(job.frozen,m.frozen,job.from as u32,job.to as u32,m.from as u32,m.to as u32).unwrap()")
    s=s.replace("list.partition_point(|p| p.first.as_slice() <= b)","walk_through(list.len(),b,|i|&list[i].first)")
    s=s.replace("f.0.partition_point(|row| row.0 <= b)","walk_through(f.0.len(),b,|i|f.0[i].0)")
    start=s.index("        let (mut run, mut put)")
    end=s.index("        self.save_summary",start)
    s=s[:start]+"""        let mut state=[0;8];
        let mut summary=Vec::new();
        for (key,value,_,pointed) in rows{
            let (f,len)=if pointed{
                let p=super::values::Pointer::decode(value.as_deref().unwrap_or_default())?;
                summary.push((p.file,p.length));
                (p.file,p.length)
            }else{(0,0)};
            if crate::k::sw_writer_row(&mut state,key.len() as u32,value.is_none(),pointed,f,len).unwrap(){
                rest.first=key.clone();
            }
            rest.last=key;
        }
        [rest.rows,rest.deletes,rest.stretch,rest.leading_deletes,rest.trailing_deletes,rest.values,rest.named,_]=state;
"""+s[end:]
    path.write_text(s+"""
fn walk_through<'a>(n:usize,b:&[u8],key:impl Fn(usize)->&'a [u8])->usize{
    let mut state=[0;3];
    let mut found:&[u8]=&[];
    loop{
        let at=crate::k::sw_table_search(&mut state,n as u32,b,found,true).unwrap();
        if at==u32::MAX{return state[1] as usize}
        found=key(at as usize);
    }
}
""")
    here=Path(__file__).parent
    s=forward(path.read_text(),{"read_tails":(here/"slice_tails.rs").read_text()})
    s=s.replace("use std::collections::BTreeSet;","")
    start=s.index("        let output: BTreeSet")
    end=s.index("        let (mut runs",start)
    s=s[:start]+"        let output=SlicePlaces::new(&written.output);\n"+s[end:]
    start=s.index("            let taken_places: BTreeSet")
    end=s.index("            if let Some(rest) = rest",start)
    s=s[:start]+(here/"slice_edit.rs").read_text()+s[end:]
    s=s.replace("let to = job.from + runs.len();","let to=crate::k::sw_slice_more(written.stopped.is_some(),job.from as u32,runs.len() as u32).unwrap() as usize;")
    s=s.replace("Some(after) if to > job.from","Some(after) if to!=u32::MAX as usize")
    path.write_text(s+"\n"+(here/"slice_places.rs").read_text())

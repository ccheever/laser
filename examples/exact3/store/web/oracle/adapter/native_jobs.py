from pathlib import Path
import shutil
here=Path(__file__).parent

def change_native_jobs(src,forward):
    root=src/"native/runs"
    shutil.copyfile(here/"native_policy.rs",root/"policy.rs")
    p=root/"budget.rs"
    s=forward(p.read_text(),{
        "read_room":"""#[cfg(any(test,feature="observe"))]
            let whole=self.seed==super::Seed::BuiltWhole || self.whole;
            #[cfg(not(any(test,feature="observe")))]
            let whole=false;
            k::sw_read_room(self.read.get(),self.call_from,whole).unwrap()""",
        "admits_read":"""let ok=k::sw_read_admit(bytes,self.read_room()).unwrap();
            if !ok{self.read_stalled.set(true);}
            ok""",
        "header_read":"""k::sw_header_read(self.checked.borrow().contains(&file)).unwrap()""",
        "read_chunk":"""let mut plan=[0;3];
            let op=k::sw_read_chunk(offset,length,bytes.len() as u64,self.read_room(),self.header_read(file),&mut plan).unwrap();
            if op!=0{
                self.check(files,file,Some(values))?;
                let have=bytes.len();
                bytes.resize(plan[2] as usize,0);
                files.read(file,plan[0],&mut bytes[have..]).map_err(file_error)?;
                self.read.set(self.read.get()+plan[1]);
            }
            if op!=2{self.read_stalled.set(true);}
            Ok(op==2)"""
    })
    p.write_text(s+"\nuse crate::k;\n")
    p=root/"spare.rs"
    s=forward(p.read_text(),{
        "take":"""let mut slots=self.words();
            let mut id=[0];
            let ok=k::sw_spare_take(&mut slots,number,&mut id).unwrap();
            self.restore(slots);
            ok.then_some(id[0])""",
        "lacking":"k::sw_staging(self.streams.map(Stream::words).as_flattened(),self.unstaged,false,false).unwrap()!=0",
        "staging_due":"k::sw_staging(self.streams.map(Stream::words).as_flattened(),self.unstaged,frozen,!self.list.is_empty()).unwrap()==2",
        "in_use":"k::sw_in_use(&self.streams.map(|s|s.open.map_or(u64::MAX,u64::from)),number).unwrap()",
        "stream":"k::sw_stream(job.frozen,job.from as u32,job.to as u32,self.list.len() as u32).unwrap() as usize",
        "stage":(here/"stage.rs").read_text(),
    })
    p.write_text(s+"\n"+(here/"streams.rs").read_text())

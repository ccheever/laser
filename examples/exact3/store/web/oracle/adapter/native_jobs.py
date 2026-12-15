from pathlib import Path
import shutil
here=Path(__file__).parent

def change_native_jobs(src,forward):
    root=src/"native/runs"
    shutil.copyfile(here/"native_policy.rs",root/"policy.rs")
    p=root/"budget.rs"
    s=forward(p.read_text(),{
        "start_reading":"""let mut meter=[self.read.get(),self.call_from,self.read_stalled.get() as u64];
            assert!(k::sw_read_begin(&mut meter).unwrap());
            self.call_from=meter[1];
            self.read_stalled.set(meter[2]!=0);""",
        "read_room":"""#[cfg(any(test,feature="observe"))]
            let whole=self.seed==super::Seed::BuiltWhole || self.whole;
            #[cfg(not(any(test,feature="observe")))]
            let whole=false;
            k::sw_read_room(self.read.get(),self.call_from,whole).unwrap()""",
        "admits_read":"""let ok=k::sw_read_admit(bytes,self.read_room()).unwrap();
            self.finish_read(0,ok)""",
        "header_read":"""k::sw_header_read(self.checked.borrow().contains(&file)).unwrap()""",
        "read_chunk":"""let mut plan=[0;3];
            let op=k::sw_read_chunk(offset,length,bytes.len() as u64,self.read_room(),self.header_read(file),&mut plan).unwrap();
            if op!=0{
                self.check(files,file,Some(values))?;
                let have=bytes.len();
                bytes.resize(plan[2] as usize,0);
                files.read(file,plan[0],&mut bytes[have..]).map_err(file_error)?;
            }
            Ok(self.finish_read(plan[1],op==2))"""
    })
    s=s[:s.index("#[derive(Default)]")]+(here/"job_pages.rs").read_text()+s[s.index("impl Parts {"):]
    s=forward(s,{"prepare_tables":(here/"job_prepare.rs").read_text()})
    p.write_text(s+"\nuse crate::k;\n")
    p=root/"spare.rs"
    s=forward(p.read_text(),{
        "spares":"""let slots=self.words();
            std::array::from_fn(|i|u32::try_from(k::sw_stage_number(&slots,i as u32).unwrap()).ok())""",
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
        "take_staged":"""let mut counts=self.stage_counts();
            let mut slots=self.streams[stream].words();
            for &(number,_) in touched{
                let mut file=[0;5];
                if k::sw_stage_first(&mut slots,number,stream as u32,&mut counts,&mut file).unwrap(){
                    self.files.insert(number,RunFile{number:file[0] as u32,id:file[1],end:file[2],referenced:file[3],values:file[4]!=0});
                }
            }
            self.streams[stream].restore(slots);
            self.restore_stage_counts(counts);""",
    })
    p.write_text(s+"\n"+(here/"streams.rs").read_text())

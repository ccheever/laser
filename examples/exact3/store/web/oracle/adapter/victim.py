from pathlib import Path


def select_victim(src,forward):
    path=src/"native/runs/relocate.rs"
    text=path.read_text()
    start=text.index("        let candidates = cold.candidates")
    end=text.index("\n    }",start)
    text=text[:start]+Path(__file__).with_suffix(".rs").read_text()+text[end:]
    text=text.replace("        let bit = 1u64 << (file % 64);","")
    text=text.replace("p.named & bit != 0","crate::k::sw_victim_names(p.named,file).unwrap()")
    text=forward(text,{
        "relocate":Path(__file__).with_name("transfer.rs").read_text(),
        "retire":"""if let Some(r)=active {
                if crate::k::sw_victim_retire(r.file,file).unwrap(){*active=None;}
            }""",
        "relocation_bytes":"""if let Some(r)=self.relocating {
                return crate::k::sw_victim_charge(self.files[&r.file].referenced,0,r.plan,r.rewritten,true).unwrap()
            }
            self.candidates().map(|f|crate::k::sw_victim_charge(f.referenced,self.used(f),0,0,false).unwrap()).max().unwrap_or(0)""",
        "planned":"""#[cfg(any(test,feature="observe"))]
            let estimate=self.seed==super::Seed::SetOnlyR;
            #[cfg(not(any(test,feature="observe")))]
            let estimate=false;
            let mut work=[0,0,1,0];
            let stop=self.stop();
            for part in self.suggesting(file){
                let length=u64::from(part.length);
                if let Some(summary)=self.summary(&part) {
                    for &(named,bytes) in summary.iter() {
                        assert!(crate::k::sw_victim_pointer(&mut work,stop,length,file,named,bytes,false,estimate).unwrap());
                    }
                }
                assert!(crate::k::sw_victim_pointer(&mut work,stop,length,file,0,0,true,estimate).unwrap());
            }
            (work[0],work[2])"""
    })
    path.write_text(text)

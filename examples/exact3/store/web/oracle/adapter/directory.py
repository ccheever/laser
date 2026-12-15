from pathlib import Path
here=Path(__file__).parent

def open_store(text,forward):
    text=forward(text,{
        "check_empty":"""let mut c=[0;2];
            let mut length=0;
            loop{
                match k::sw_empty_files(&mut c,present,length).unwrap(){
                    0=>return Ok(()),
                    1=>length=files.len(c[1]).map_err(file_error)?,
                    2=>return Err(damage("neither manifest identifies the files")),
                    _=>unreachable!()
                }
            }""",
        "destroy_checked":(here/"destroy.rs").read_text()
    })
    text=text.replace('!present.contains(&0) || !present.contains(&1)','!k::sw_has_slots(&present).unwrap()')
    start=text.index('        let epoch = match requested')
    end=text.index('        let claim = true;',start)
    text=text[:start]+"""        #[cfg(test)]
        let skip=self.defect==checks::Defect::LowerEpoch;
        #[cfg(not(test))]
        let skip=false;
        let mut target=[0;2];
        match k::sw_open_target(next_writer,requested.unwrap_or(0),state.epoch,state.log.unwrap_or(0),state.next,skip,&mut target).unwrap(){
            0=>(),
            1=>return Err(damage("the epoch cannot advance").into()),
            2=>return Err(Refusal::Superseded{requested:requested.unwrap(),recorded:state.epoch}.into()),
            _=>unreachable!()
        }
        let epoch=target[0];
        let live=target[1] as u32;
"""+text[end:]
    start=text.index("        let finished: Vec<_> = present")
    end=text.index("        let quota = space::Quota::open",start)
    text=text[:start]+"        let finished=space::opening_files(&files,&present,state,live);\n"+text[end:]
    start=text.index("            if keep != head.extent")
    end=text.index("            frozen_records =",start)
    text=text[:start]+"""            let mut saved=[0;2];
            match k::sw_frozen_replay(keep,head.extent,last.number,last.end,&mut saved).unwrap(){
                0=>(),
                1=>return Err(damage("frozen log has a rejected suffix").into()),
                2=>return Err(Refusal::Full.into()),
                _=>unreachable!()
            }
            first=saved[0];
            frozen_extent=saved[1];
"""+text[end:]
    start=text.index("        // A first store has no epoch")
    end=text.index("    fn check_epoch",start)
    text=text[:start]+(here/"open_finish.rs").read_text()+"    }\n\n"+text[end:]
    start=text.index("    let slot = 1 - prev;")
    end=text.index("    manifest::write(files, slot",start)
    text=text[:start]+"""    #[cfg(test)]
    let overwrite=defect==checks::Defect::OverwriteManifest;
    #[cfg(not(test))]
    let overwrite=false;
    let slot=k::sw_publish_slot(prev,state.generation,overwrite).unwrap();
"""+text[end:]
    text=text.replace("self.stopped.is_none() && (epoch != self.state.epoch || self.state.log.is_none())",
        "k::sw_epoch_due(self.stopped.is_some(),epoch,self.state.epoch,self.state.log.is_some()).unwrap()")
    return text

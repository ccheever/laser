impl PoisonLedger for FilePoisonLedger {
    fn load(&self)->Vec<((u64,u64),PoisonState)> {
        let bytes=fs::read(&self.path).unwrap_or_default();
        let mut rows=vec![0;MAX_POISON_ENTRIES*4];
        let count=crate::k::sh_ledger_read(&bytes,&mut rows).unwrap();
        rows.chunks_exact(4).take(count as usize).map(|r|((r[0],r[1]),PoisonState{
            unblessed_attempts:r[2] as u8,quarantined:r[3]!=0
        })).collect()
    }
    fn save(&mut self,entries:&[((u64,u64),PoisonState)])->Result<(),CoreFault> {
        let t:Vec<_>=entries.iter().flat_map(|((a,b),s)|[*a,*b,s.unblessed_attempts as u64,s.quarantined as u64]).collect();
        let mut b=vec![0;POISON_LEDGER_MAX_BYTES];
        let result=crate::k::sh_ledger_write(&t,&mut b).unwrap();
        assert_eq!(result as u32,0);
        b.truncate((result>>32) as usize);
        let parent=self.path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        let name=self.path.file_name().and_then(|s|s.to_str()).unwrap_or("widget_quarantine");
        let mut tmp=PathBuf::new();
        let mut file=None;
        let mut done=0;
        let mut ok=true;
        loop {
            done=crate::k::sh_ledger_step(done,ok,std::slice::from_mut(&mut self.write_seq)).unwrap();
            ok=match done {
                0=>return Ok(()),
                1=>fs::create_dir_all(parent).is_ok(),
                2=>{
                    tmp=parent.join(format!(".{name}.tmp-{}-{:p}-{}",std::process::id(),self as *const Self,self.write_seq));
                    file=OpenOptions::new().write(true).create(true).truncate(true).open(&tmp).ok();
                    file.is_some()
                }
                3=>file.as_mut().unwrap().write_all(&b).is_ok(),
                4=>file.as_ref().unwrap().sync_all().is_ok(),
                5=>{drop(file.take());fs::rename(&tmp,&self.path).is_ok()}
                6=>{file=File::open(parent).ok();file.is_some()}
                7=>file.as_ref().unwrap().sync_all().is_ok(),
                8=>fs::remove_file(&tmp).is_ok(),
                9=>return Err(CoreFault::AllocationRefused),
                _=>unreachable!()
            }
        }
    }
}

impl WidgetHost {
    fn drive_ack(&mut self,bless:Option<(u64,u64)>)->Option<u64>{
        let mut done=0;
        let mut ok=true;
        let mut epoch=None;
        loop {
            done=crate::k::sh_ack(done,ok,bless.is_some(),epoch.is_some()).unwrap();
            match done {
                0=>return None,
                1=>epoch=self.session.take_revision().map(|r|r.epoch),
                2=>ok=self.session.acknowledge(epoch.unwrap()).is_ok(),
                3=>self.arenas.advance_ack(epoch.unwrap()),
                4=>{let (a,b)=bless.unwrap();self.arenas.bless_widget(a,b);}
                5=>{self.session.forget_settled_outcomes();}
                6=>return epoch,
                _=>unreachable!()
            }
        }
    }
}

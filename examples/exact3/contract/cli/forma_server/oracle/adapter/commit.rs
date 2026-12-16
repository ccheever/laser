    fn commit(&mut self,files:&[(String,String,Vec<Op>)],expected:&[(String,String)]) -> Result<(),Value> {
        use crate::fs_ffi as k;
        let state=self.state();
        let journal=state.join("forma.journal");
        let staged=state.join("forma.journal.tmp");
        let mut renames:Vec<Rename>=Vec::with_capacity(files.len());
        let mut ticket=[1,1,0,0,0,u32::try_from(files.len()).unwrap(),0,0];
        let mut failure=String::new();
        let mut status=0;
        loop {
            let [session,generation,sequence,..]=ticket;
            match k::cli_fs_commit(&mut ticket,session,generation,sequence,status).unwrap() {
                4=>{},
                0=>return Ok(()),
                1=>return Err(json!({"message": failure})),
                2=>{
                    self.recheck();
                    let files=self.snapshot().map(|s|files_json(&s)).unwrap_or(Value::Null);
                    let path=&expected[ticket[7] as usize].0;
                    return Err(json!({"conflict":true,"message":format!("{path} changed while the write was planned"),"files":files,"stale":[path]}));
                }
                3=>self.stop(failure),
                9=>std::process::exit(9),
                _=>panic!("invalid journal completion")
            }
            let row=ticket[4] as usize;
            let result: Result<(),String> = match ticket[3] {
                2=>self.same_state(),
                3=>read_plain(&journal).and_then(|x|if x.is_none(){Ok(())} else {
                    Err("a journal from an unfinished write is outstanding; restart the server to complete it".into())
                }),
                4=>{
                    let (path,text,_)=&files[row];
                    self.next+=1;
                    let tmp=format!("forma-{}-{}.tmp",self.session,self.next);
                    let written=no_follow(OpenOptions::new().write(true).create_new(true))
                        .open(state.join(&tmp)).and_then(|mut f|{
                            f.write_all(text.as_bytes())?;
                            f.sync_all()
                        }).map_err(|e|format!(".exact/{tmp}: {e}"));
                    renames.push(Rename{tmp,file:path.clone(),digest:digest(text.as_bytes()),
                        before:expected.iter().find(|(p,_)|p==path).map(|(_,d)|d.clone()).unwrap_or_default()});
                    written
                }
                5=>sync_dir(&state).map_err(|e|format!(".exact: {e}")),
                6=>{
                    let fields=renames.iter().flat_map(|r|[&*r.before,&*r.digest,&*r.file,&*r.tmp]).collect::<Vec<_>>();
                    let packet=crate::forma::packet(0,0,&fields);
                    let mut buf=vec![0;packet.len()];
                    let size=loop {
                        match k::cli_fs_journal(&packet,&mut buf).unwrap() {
                            -1 if buf.len() < u32::MAX as usize=>buf.resize((2*buf.len()).min(u32::MAX as usize),0),
                            n=>break usize::try_from(n).unwrap()
                        }
                    };
                    no_follow(OpenOptions::new().write(true).create_new(true))
                        .open(&staged).and_then(|mut j|{
                            j.write_all(&buf[..size])?;
                            j.sync_all()
                        }).and_then(|()|std::fs::rename(&staged,&journal)).map_err(|e|format!("the journal: {e}"))
                }
                7=>sync_dir(&state).map_err(|e|format!(".exact, after its journal: {e}")),
                8=>match expected.get(row) {
                    None=>Ok(()),
                    Some((path,d))=>match read_plain(&self.dir.join(path)) {
                        Ok(Some(b)) if digest(&b)==*d=>Ok(()),
                        _=>Err(String::new()),
                    },
                },
                9=>{
                    let r=&renames[row];
                    std::fs::rename(state.join(&r.tmp),self.dir.join(&r.file)).map_err(|e|format!("{}: {e}",r.file))
                }
                10=>self.sync_files(renames.iter().map(|r|r.file.as_str())),
                11=>std::fs::remove_file(&journal).map_err(|e|format!("the journal: {e}")),
                12|13=>sync_dir(&state).map_err(|e|format!(".exact, after removing its journal: {e}")),
                14=>std::fs::remove_file(&journal).map_err(|e|format!("withdrawing the journal: {e}")),
                15=>sync_dir(&state).map_err(|e|format!("withdrawing the journal: {e}")),
                16=>Ok(()),
                17=>{let _=std::fs::remove_file(state.join(&renames[row].tmp));Ok(())},
                18=>{let _=std::fs::remove_file(&staged);Ok(())},
                19=>match read_plain(&journal){Ok(None)=>Ok(()),_=>Err(failure.clone())},
                20=>self.recover().map_err(|e|format!("a write stopped part way and could not be completed: {e}")),
                21=>match read_plain(&self.dir.join(&renames[row].file)){
                    Ok(Some(b)) if digest(&b)==renames[row].digest=>Ok(()),
                    _=>Err("a write stopped part way, and its files do not have its new text".into()),
                },
                22=>if std::env::var_os("EXACT_FORMA_CRASH_AFTER_RENAME").is_some(){Err(String::new())}else{Ok(())},
                _=>unreachable!()
            };
            status=u32::from(result.is_err());
            if let Err(e)=result {
                if matches!(ticket[3],9..=11){eprintln!("contract forma serve: {e}");}
                failure=e;
            }
        }
    }

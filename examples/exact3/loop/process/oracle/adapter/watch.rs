struct Watch {
    input: Vec<u8>,
    state: [u64;48],
    bytes: Vec<u8>,
    watcher: Option<Child>,
    writer: Option<std::io::PipeWriter>,
    directory: Option<std::path::PathBuf>,
}

impl Watch {
    fn start_with(groups_dir: Option<&Path>, supervised: bool) -> Result<Option<Self>, String> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let mut input=(supervised as u64).to_le_bytes().to_vec();
        input.extend((groups_dir.is_some() as u64).to_le_bytes());
        input.extend((std::process::id() as u64).to_le_bytes());
        input.extend(SEQ.fetch_add(1,Ordering::Relaxed).to_le_bytes());
        let mut watch=Self {input,state:[0;48],bytes:vec![0;4096],
            watcher:None,writer:None,directory:groups_dir.map(Path::to_owned)};
        watch.drive(0)?;
        Ok((watch.state[4]==159).then_some(watch))
    }

    fn pgid(&self) -> i32 { self.watcher.as_ref().unwrap().id() as i32 }

    fn drive(&mut self, action:u32) -> Result<(),String> {
        use std::os::unix::process::CommandExt;
        use std::os::unix::ffi::OsStrExt;
        let mut op=k::ffi::lo_process_step(action,2,&self.input,&mut self.state,&mut self.bytes,&[]).unwrap();
        let mut lock=None;
        let mut rd=None;
        let mut ready=None;
        let mut gate=None;
        let mut started=Instant::now();
        let mut failure=None;
        while op!=0 {
            let s=self.state;
            let mut r=[s[1],0,0,s[2],s[3],0];
            let result=(||->Result<(),String>{
                match s[4] {
                    150=>lock=Some(spawn_lock()),
                    151=>{
                        let (reader,writer)=std::io::pipe().map_err(|e|process_error(e,||"open the group watch".into()))?;
                        rd=Some(reader);
                        self.writer=Some(writer);
                    }
                    152=>{
                        let (reader,writer)=std::io::pipe().map_err(|e|process_error(e,||"open the group watch gate".into()))?;
                        ready=Some(reader);
                        gate=Some(writer);
                    }
                    153=>{
                        let nonce=std::ffi::OsStr::from_bytes(&self.bytes[..s[21] as usize]);
                        let wire=&self.bytes[s[7] as usize..][..s[8] as usize];
                        let mut argv=wire.split(|b|*b==0).map(std::ffi::OsStr::from_bytes);
                        let ch=Command::new(argv.next().unwrap()).args(argv).arg(nonce)
                            .stdin(rd.take().unwrap()).stdout(gate.take().unwrap()).stderr(Stdio::null())
                            .process_group(0).spawn().map_err(|e|process_error(e,||"start the group watch".into()))?;
                        r[1]=u64::from(ch.id());
                        self.watcher=Some(ch);
                        drop(lock.take());
                    }
                    154=>{
                        if let Err(e)=ready.as_mut().unwrap().read(&mut [0u8]) {
                            r[2]=e.raw_os_error().unwrap_or(-1) as u64;
                        }
                    }
                    155=>r[1]=exited(self.watcher.as_mut().unwrap())? as u64,
                    156=>{let _=std::fs::create_dir_all(self.directory.as_ref().unwrap());}
                    157=>{
                        if let Some(out)=run_ps(&["-o","lstart=","-p",&self.pgid().to_string()]) {
                            r[5]=out.stdout.len() as u64;
                            if r[5]<=s[10] {self.bytes[s[9] as usize..][..out.stdout.len()].copy_from_slice(&out.stdout);}
                        }
                    }
                    158=>std::fs::write(self.directory.as_ref().unwrap().join(self.pgid().to_string()),
                        &self.bytes[..s[8] as usize]).map_err(|e|process_error(e,||"record supervised group".into()))?,
                    160=>drop(self.writer.take()),
                    161|164|166|168=>{
                        let sig=if matches!(s[4],161|166) {libc::SIGKILL} else {0};
                        r[2]=(unsafe{libc::kill(-self.pgid(),sig)}!=0) as u64;
                    }
                    162=>{let _=self.watcher.as_mut().unwrap().wait();}
                    163=>started=Instant::now(),
                    165=>r[1]=started.elapsed().as_nanos() as u64,
                    167=>std::thread::sleep(Duration::from_millis(s[6])),
                    169=>{let _=std::fs::remove_file(self.directory.as_ref().unwrap().join(self.pgid().to_string()));}
                    _=>unreachable!(),
                }
                Ok(())
            })();
            if let Err(error)=result {
                failure=Some(error);
                r[2]=200;
            }
            op=k::ffi::lo_process_step(1,2,&self.input,&mut self.state,&mut self.bytes,&r).unwrap();
        }
        match self.state[15] {
            0=>Ok(()),
            155=>Err("the group watch exited before supervising its group".into()),
            _=>Err(failure.unwrap_or_else(||"invalid watch request".into())),
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        if self.state[4]==159 {let _=self.drive(2);}
    }
}

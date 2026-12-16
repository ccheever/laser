    pub(crate) fn replace(
        &mut self, path: &Path, bytes: &[u8], mut through: impl FnMut(Step),
    ) -> Result<(), Refusal> {
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
        let steps=[Step::TemporaryWrite,Step::FileFlush,Step::Rename,Step::DirectoryFlush];
        #[cfg(debug_assertions)]
        let (seed,stop,full)={
            let index=|v| steps.iter().position(|&s|Some(s)==v).map_or(0,|n|u32::try_from(n).unwrap()+1);
            let (seed,full)=match self.seed {
                Some(DirectorySeed::WriteInPlace)=>(1,0),
                Some(DirectorySeed::DoneAtWrite)=>(2,0),
                Some(DirectorySeed::DirectoryOpenFails)=>(3,0),
                Some(DirectorySeed::DirectoryOpenFailureReturned)=>(4,0),
                Some(DirectorySeed::FullAt(s))=>(0,index(Some(s))),
                _=>(0,0),
            };
            (seed,index(self.stop),full)
        };
        #[cfg(not(debug_assertions))]
        let (seed,stop,full)=(0,0,0);
        let mut file:Option<File>=None;
        let mut temporary=PathBuf::new();
        let (mut txn,mut completion)=(gn::GnReplace::default(),0);
        let classify=|e:io::Error|gn::gn_os_error(e.raw_os_error().unwrap_or(0)).unwrap();
        loop {
            let request=gn::gn_issue(&mut txn,completion,seed,stop,full).unwrap();
            let io=match request {
                1..=4=>{through(steps[(request-1)as usize]);Ok(())}
                5=>{
                    let mut name=[0;32];
                    let n=gn::gn_temporary(txn,std::process::id(),&mut name).unwrap();
                    temporary=parent.join(std::str::from_utf8(&name[..n as usize]).unwrap());
                    match OpenOptions::new().write(true).create_new(true).open(&temporary) {
                        Ok(f)=>{file=Some(f);Ok(())}
                        Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>{completion=3;continue}
                        Err(e)=>Err(e)
                    }
                }
                6=>file.as_mut().unwrap().write_all(bytes),
                7=>file.as_ref().unwrap().sync_all(),
                8=>fs::rename(&temporary,path),
                9=>sync_directory(parent),
                10|11=>fs::remove_file(&temporary),
                12=>OpenOptions::new().write(true).open(path).and_then(|mut f|f.write_all(&bytes[..bytes.len()/2])),
                13..=16=>{self.record(steps[(request-13)as usize]);Ok(())}
                100=>return Ok(()),
                101=>return Err(Refusal::Unavailable),
                102=>return Err(Refusal::Quota{size:bytes.len()}),
                103=>return Err(Refusal::Fault),
                _=>unreachable!(),
            };
            completion=io.err().map_or(0,classify);
        }
    }

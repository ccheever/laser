        let seed=match _seed{
            Some(DirectorySeed::CleanupUnlocked)=>1,
            Some(DirectorySeed::ParentFlushFailsOnce) if cfg!(debug_assertions)=>2,
            Some(DirectorySeed::RelativeUnresolved) if cfg!(debug_assertions)=>3,
            Some(DirectorySeed::SkipParentFlush) if cfg!(debug_assertions)=>4,
            Some(DirectorySeed::DirectoryOpenFails|DirectorySeed::DirectoryOpenFailureReturned) if cfg!(debug_assertions)=>6,
            _=>0
        };
        let mut writer=Writer::default();
        #[cfg(debug_assertions)]
        {writer.seed=_seed;}
        let mut path=dir.to_owned();
        let mut parent=path.clone();
        let mut state=[0;4];
        let mut lock:Option<File>=None;
        let mut callback=Some(at_lock);
        let mut entries=None;
        let mut entry:Option<fs::DirEntry>=None;
        let (mut request,mut reply)=(0,0);
        loop{
            let name=entry.as_ref().map(|e|e.file_name()).unwrap_or_default();
            request=gn::gn_open(request,reply,seed,dir.is_absolute(),name.as_encoded_bytes(),&mut state).unwrap();
            let result:io::Result<u32>=match request{
                1=>std::env::current_dir().map(|p|{path=p.join(dir);parent=path.clone();0}),
                2=>Ok(if parent.exists(){0}else{4}),
                3=>Ok(if parent.pop(){8}else{0}),
                4=>{
                    let current=path.ancestors().nth(state[0]as usize).unwrap();
                    parent=path.clone();
                    match fs::create_dir(current){
                        Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>Ok(5),
                        r=>r.map(|_|0)
                    }
                }
                5=>Ok(if parent.pop(){8}else{0}),
                6=>sync_directory(&parent).map(|_|0),
                7=>{writer.record(Step::ParentDirectoryFlush);Ok(0)}
                8=>OpenOptions::new().read(true).write(true).create(true).truncate(false)
                    .open(path.join(LOCK)).map(|f|{lock=Some(f);0}),
                9=>{callback.take().unwrap()();Ok(0)}
                10=>lock.as_ref().unwrap().lock().map(|_|0),
                11=>fs::read_dir(&path).map(|d|{entries=Some(d);0}),
                12=>match entries.as_mut().unwrap().next(){
                    None=>Ok(6),
                    Some(r)=>r.map(|e|{entry=Some(e);7})
                }
                13=>fs::remove_file(entry.take().unwrap().path()).map(|_|0),
                14=>sync_directory(&path).map(|_|0),
                15=>lock.as_ref().unwrap().unlock().map(|_|0),
                100=>return Ok(Self{dir:path,lock:lock.unwrap(),#[cfg(debug_assertions)]seed:_seed,writer}),
                _=>return Err(gn_failure(request,0))
            };
            reply=result.unwrap_or_else(|e|gn::gn_os_error(e.raw_os_error().unwrap_or_default()).unwrap());
        }
    }

    fn blob(dir:&Path,lock:&File,skip:bool,fail:bool,op:u32,name:&str,bytes:&[u8],write:impl FnOnce()->Result<(),Refusal>,mut record:impl FnMut())->Result<Option<Vec<u8>>,Refusal>{
        let mut write=Some(write);
        let mut data=None;
        let mut prior=[0];
        let (mut request,mut reply)=(0,0);
        loop{
            request=gn::gn_blob(op,request,reply,skip,fail,name.as_bytes(),&mut prior).unwrap();
            let io=match request{
                1=>lock.lock(),
                2=>{reply=match write.take().unwrap()(){
                    Ok(())=>0,Err(Refusal::Unavailable)=>1,Err(Refusal::Quota{..})=>2,Err(Refusal::Fault)=>3,Err(Refusal::Name)=>4
                };continue}
                3=>fs::read(dir.join(file_name(name))).map(|v|data=Some(v)),
                4=>fs::remove_file(dir.join(file_name(name))),
                5=>sync_directory(dir),
                6=>{record();Ok(())}
                7=>lock.unlock(),
                100|105=>return Ok(data),
                _=>return Err(gn_failure(request,bytes.len()))
            };
            reply=match io{
                Ok(())=>0,
                Err(e) if e.kind()==io::ErrorKind::NotFound&&(request==3||request==4)=>4,
                Err(e)=>gn::gn_os_error(e.raw_os_error().unwrap_or_default()).unwrap()
            }
        }
    }

    fn faults(&self)->(bool,bool){
        #[cfg(debug_assertions)]
        let skip=self.seed==Some(DirectorySeed::SkipMissingDropFlush);
        #[cfg(not(debug_assertions))]
        let skip=false;
        #[cfg(debug_assertions)]
        let fail=matches!(self.writer.seed,Some(DirectorySeed::DirectoryOpenFails|DirectorySeed::DirectoryOpenFailureReturned));
        #[cfg(not(debug_assertions))]
        let fail=false;
        (skip,fail)
    }

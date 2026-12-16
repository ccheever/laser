    let pending = host.with_extension(HOST_BUILD_MARKER);
    let lock_path = host.with_extension("lock");
    let holder = pending.join(BUILDER_HOLDER);
    let temporary = pending.join("holder.tmp");
    let unavailable = |e:std::io::Error| Failure::from(format!(
        "prebuilt host {key} rebuild unavailable: {e}; check the host cache directory and retry"));
    let mut open = Some(open_lock);
    let mut notice = Some(notice);
    let mut fd:Option<fs::File> = None;
    let mut deadline = None;
    let mut owner:Option<BuilderIdentity> = None;
    let mut record=Vec::new();
    let mut error=None;
    let mut j=[0u64;6];
    let mut action=0;
    loop {
        let mut remaining=0;
        let answer=(|| -> Result<u32> {
            match action {
                0=>(),
                1=>{
                    fd=Some(open.take().unwrap()(&lock_path).map_err(unavailable)?);
                    deadline=Some(Instant::now()+wait);
                }
                2=>match fd.as_ref().unwrap().try_lock(){
                    Ok(())=>(),
                    Err(fs::TryLockError::WouldBlock)=>return Ok(1),
                    Err(fs::TryLockError::Error(e))=>return Err(unavailable(e)),
                },
                3=>notice.take().unwrap()(key),
                4=>remaining=deadline.unwrap().saturating_duration_since(Instant::now()).as_nanos().try_into().unwrap_or(u64::MAX),
                5=>std::thread::sleep(Duration::from_nanos(j[5])),
                6=>return Ok(host.exists() as u32),
                7=>match fs::read(&holder){
                    Ok(raw)=>owner=Some(serde_json::from_slice(&raw).map_err(|e|
                        format!("prebuilt host {key} has an unreadable builder identity: {e}; check its .{HOST_BUILD_MARKER} entry"))?),
                    Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(1),
                    Err(e)=>return Err(unavailable(e)),
                },
                8=>return Ok(owner.as_ref().unwrap().still_running()? as u32),
                9=>{
                    let pid=std::process::id();
                    let process=process_identity(pid)?.ok_or("cannot identify the host builder; check ps")?;
                    record.resize(64+6*process.len(),0);
                    let n=k::at_prebuilt_holder(pid,process.as_bytes(),&mut record).unwrap();
                    record.truncate(n.try_into().unwrap());
                    owner=Some(BuilderIdentity{pid,process});
                }
                10=>match fs::remove_dir_all(&pending){
                    Ok(())=>(),
                    Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(1),
                    Err(e)=>return Err(unavailable(e)),
                },
                11=>fs::create_dir(&pending).map_err(unavailable)?,
                12=>fs::write(&temporary,&record).map_err(unavailable)?,
                13=>fs::rename(&temporary,&holder).map_err(unavailable)?,
                17=>{let _=fs::remove_dir_all(&pending);}
                18=>{let _=fd.as_ref().unwrap().unlock();}
                19=>drop(fd.take()),
                _=>unreachable!(),
            }
            Ok(0)
        })();
        let status=answer.unwrap_or_else(|e|{error=Some(e);2});
        action=k::at_prebuilt_lease(&mut j,action,status,remaining).unwrap();
        if action==14 {
            return Ok(Some(HostBuild{pending,owner:owner.unwrap(),_lock:BuilderLock(fd.unwrap()),job:j}))
        }
        if action==20 {
            return match j[4] {
                1=>Ok(None),
                2=>Err(format!("prebuilt host {key} rebuild unavailable; wait for its builder (lock: {})",lock_path.display()).into()),
                3=>Err(error.unwrap()),
                _=>unreachable!(),
            }
        }
    }

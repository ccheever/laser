    use std::io::{Error,ErrorKind};
    let mut files: [Option<fs::File>;6] = Default::default();
    let mut listing: Option<fs::ReadDir> = None;
    let mut entry: Option<fs::DirEntry> = None;
    let mut temp: Option<tempfile::TempDir> = None;
    let mut error = None;
    let mut state = [0u64;21];
    let mut reply = [0u64;6];
    let mut action = 0;
    loop {
        let name = entry.as_ref().map(fs::DirEntry::file_name).unwrap_or_default();
        let op = lo_abi::lo_gate_index(action,name.as_encoded_bytes(),&mut state,&reply).unwrap();
        if op == 0 {
            if let Some(e)=error {
                return Err(e);
            }
            assert_eq!((state[11],state[16]),(0,48));
            return Ok((temp.take().unwrap(),files[5].take().unwrap()));
        }
        action = 1;
        reply = [state[1],0,0,state[2],state[3],0];
        let h = state[2] as usize;
        let effect = (|| -> std::io::Result<()> {
            match (op,h) {
                (18,0) => fs::create_dir_all(directory)?,
                (2,1) => files[1]=Some(open_lock(&directory.join("sweep"))?),
                (2,3) => {
                    let live = entry.as_ref().unwrap().path().join("live");
                    match fs::File::options().append(true).open(live) {
                        Ok(file) => files[3]=Some(file),
                        Err(e) if e.kind()==ErrorKind::NotFound => reply[1]=1,
                        Err(e) => return Err(e),
                    }
                }
                (2,5) => files[5]=Some(open_lock(&temp.as_ref().unwrap().path().join("live"))?),
                (11,_) => match files[h].as_ref().unwrap().try_lock() {
                    Ok(()) => (),
                    Err(fs::TryLockError::WouldBlock) if h!=5 => {
                        reply[1]=1;
                        reply[5]=deadline.saturating_duration_since(Instant::now())
                            .as_nanos().min(u64::MAX as u128) as u64;
                    }
                    Err(e) => return Err(e.into()),
                },
                (33,1) => {
                    std::thread::sleep(Duration::from_nanos(state[6]));
                    if Instant::now()>=deadline {
                        return Err(Error::new(ErrorKind::TimedOut,"lock is busy at the discovery deadline"));
                    }
                }
                (7,2) => listing=Some(fs::read_dir(directory)?),
                (34,2) => {
                    entry=listing.as_mut().unwrap().next().transpose()?;
                    reply[1]=u64::from(entry.is_some());
                }
                (6,3) => reply[1]=u64::from(entry.as_ref().unwrap().file_type()?.is_dir()),
                (9,3) => {
                    if let Err(e)=fs::remove_dir_all(entry.as_ref().unwrap().path()) {
                        if e.kind()!=ErrorKind::NotFound {
                            return Err(e);
                        }
                    }
                }
                (35,4) => temp=Some(tempfile::Builder::new().prefix("run-").tempdir_in(directory)?),
                (5,2) => drop(listing.take()),
                (5,4) => drop(temp.take()),
                (5,_) => drop(files[h].take()),
                _ => unreachable!(),
            }
            Ok(())
        })();
        if let Err(e)=effect {
            reply[2]=op as u64;
            error.get_or_insert(e);
        }
    }

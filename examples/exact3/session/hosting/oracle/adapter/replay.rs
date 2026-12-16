use ses_bindings::ffi as k;

fn text(mode: u32, input: &str) -> String {
    let mut out=Vec::with_capacity(input.len()+64);
    let mut action=mode;
    let mut tail=input.as_bytes();
    loop {
        let (page,rest)=tail.split_at(tail.len().min(u32::MAX as usize-64));
        let start=out.len();
        out.resize(start+page.len()+64,0);
        let n=k::ses_host_candidate_text(action,page,&mut out[start..]).unwrap();
        out.truncate(start+n as usize);
        if rest.is_empty(){break}
        action=1;
        tail=rest;
    }
    String::from_utf8(out).unwrap()
}

fn directory(root:&Path,carrier:&str)->PathBuf {
    use std::os::unix::ffi::OsStrExt;
    let raw=root.as_os_str().as_bytes();
    // The parent has already been created by tempfile. Its bytes fit
    // the native pathname limit. Pass long carrier names in pages.
    let limit=u32::MAX as usize-raw.len()-1;
    let (child,rest)=carrier.as_bytes().split_at(carrier.len().min(limit));
    let mut buf=vec![0;raw.len()+child.len()+1];
    let n=k::ses_hosting_path(raw,child,&mut buf).unwrap();
    let mut path=std::ffi::OsStr::from_bytes(&buf[..n as usize]).to_owned();
    for page in rest.chunks(u32::MAX as usize) {
        buf.resize(page.len(),0);
        let size=k::ses_hosting_path(&[],page,&mut buf).unwrap();
        path.push(std::ffi::OsStr::from_bytes(&buf[..size as usize]));
    }
    path.into()
}

impl ReplayLaunch {
    pub(super) fn candidate(&self, live: &Launched) -> Result<(tempfile::TempDir, Launched), String> {
        // There is exactly one attempt in this stack frame. Completions
        // and the two resource slots cannot cross into another frame.
        let mut state = k::ses_host_candidate(1, 1, 1).unwrap();
        let mut scratch: Option<tempfile::TempDir> = None;
        let mut candidate: Option<Launched> = None;
        let mut error = String::new();
        loop {
            let r = state.request;
            let result: Result<u32,String> = match r.op {
                1 => std::fs::create_dir_all(&self.scratch).map(|_| 0).map_err(|e| e.to_string()),
                2 => candidate_dir(&self.scratch).map(|d| {scratch=Some(d); 1}).map_err(|e| e.to_string()),
                3 => {
                    assert_eq!(r.resource,1);
                    let dir=directory(scratch.as_ref().unwrap().path(),&self.carrier);
                    live.replay_candidate(&dir).map(|c| {
                        candidate=c;
                        if candidate.is_some() {2} else {0}
                    })
                }
                4 => {
                    assert_eq!(r.resource,1);
                    let dir=directory(scratch.as_ref().unwrap().path(),&self.carrier);
                    self.hosts.launch_resident(&self.carrier,&self.app,&dir).map(|c| {candidate=Some(c); 2})
                }
                5 => {
                    assert_eq!(r.resource,2);
                    match candidate.as_mut().unwrap().send(Record::Relaunch).result {
                        Ok(Answered::Relaunched)=>Ok(0),
                        Err(d)=>Err(text(1,&d.message)),
                        other=>Err(text(2,&format!("{other:?}"))),
                    }
                }
                6 => {
                    assert_eq!(r.resource,2);
                    candidate.take().unwrap().send(Record::Close);
                    Ok(0)
                }
                7 => {
                    assert_eq!(r.resource,1);
                    drop(scratch.take());
                    Ok(0)
                }
                _=>unreachable!(),
            };
            let mut done=k::SesCompletion{session:r.session,epoch:r.epoch,serial:r.serial,..Default::default()};
            match result {
                Ok(slot)=>done.resource=slot,
                Err(e)=>{error=e; done.status=1;}
            }
            match k::ses_host_launch_complete(&mut state,&done,false).unwrap() {
                0=>return Ok((scratch.unwrap(),candidate.unwrap())),
                3=>continue,
                5=>return Err(error),
                _=>unreachable!(),
            }
        }
    }
}

fn candidate_dir(scratch: &Path) -> std::io::Result<tempfile::TempDir> {
    tempfile::Builder::new().prefix(&text(0,"")).tempdir_in(scratch)
}

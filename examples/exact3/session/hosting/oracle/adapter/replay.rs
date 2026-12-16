use ses_bindings::ffi as k;

fn text(mode: u32, input: &str) -> String {
    let mut buf = vec![0; input.len() + 64];
    let n = k::ses_host_candidate_text(mode, input.as_bytes(), &mut buf).unwrap();
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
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
                    let dir=scratch.as_ref().unwrap().path().join(&self.carrier);
                    live.replay_candidate(&dir).map(|c| {
                        candidate=c;
                        if candidate.is_some() {2} else {0}
                    })
                }
                4 => {
                    assert_eq!(r.resource,1);
                    let dir=scratch.as_ref().unwrap().path().join(&self.carrier);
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
            match k::ses_host_complete(&mut state,&done,false).unwrap() {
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

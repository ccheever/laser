    let at=|e|format!("{}: {e}",dir.display());
    let dir=canonical_destination(dir).map_err(at)?;
    let mut step=k::ses_start_for(1,true,false,app.is_some()).unwrap();
    let mut path=PathBuf::new();
    let mut canonical=None;
    let mut prepare=Some(prepare);
    let mut body=None;
    let mut listener=None;
    let mut why=None;
    loop {
        let (ok,special)=match step {
            2=>match dir.metadata() {
                Ok(meta)=>(true,!meta.is_dir()),
                Err(e)=>{
                    let missing=e.kind()==io::ErrorKind::NotFound;
                    why=Some(at(e));
                    (false,missing)
                }
            },
            3=>{
                path=socket_at(&dir);
                (UnixStream::connect(&path).is_ok(),false)
            }
            4=>{
                let p=app.unwrap();
                canonical=Some(p.canonicalize().map_err(|e|format!(
                    "Open app directory {}: {e}; pass an existing app directory",p.display()))?);
                (true,false)
            }
            5=>{
                body=Some(prepare.take().unwrap()(canonical.as_deref())?);
                (true,false)
            }
            6=>{
                listener=claim(&path).map_err(|e|format!("{}: {e}",path.display()))?;
                (true,listener.is_none())
            }
            7=>break,
            11=>return Ok(Started::Attached),
            12=>return Err(why.unwrap()),
            13=>return Err(at(io::Error::other("pass a directory for the session"))),
            _=>unreachable!(),
        };
        step=k::ses_start_for(step,ok,special,app.is_some()).unwrap();
    }
    let listener=listener.unwrap();
    let body=body.unwrap();
    let app=canonical;

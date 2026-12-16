fn complete(q:&k::SesRequest,status:u32)->k::SesRequest {
    let reply=k::SesCompletion{session:q.session,epoch:q.epoch,serial:q.serial,status,
        resource:q.resource,payload:0,count:0};
    k::ses_cli_next(q,&reply).unwrap()
}

// A request owns the client, child pipe and failure slot until K
// terminates. No completion or borrowed payload escapes this invocation.
fn connection(path:&Path,mut q:k::SesRequest)->Result<Client,Diagnostic>{
    let mut dir=PathBuf::new();
    let mut client=None;
    let mut child=None;
    let mut line=String::new();
    let mut error=None;
    loop {
        let reply=match q.op {
            0=>return match q.payload{
                0=>Ok(client.take().unwrap()),
                1|3|4=>Err(error.take().unwrap()),
                2=>Err(not_running()),
                _=>unreachable!(),
            },
            1|2=>crate::default_dir(path).map(|p|dir=p).map_err(|e|internal(&e.to_string())),
            3|4=>Client::connect(&dir).map(|c|client=Some(c)).map_err(|_|not_running()),
            5=>std::env::current_exe().map_err(|e|internal(&e.to_string())).and_then(|exe|
                Command::new(&exe).arg("--session").args([path,&dir]).stderr(Stdio::null())
                    .stdout(Stdio::piped()).spawn().map(|p|child=Some(p))
                    .map_err(|e|internal(&format!("{}: {e}",exe.display())))),
            6=>{
                let pipe=child.as_mut().unwrap().stdout.take().expect("piped");
                let _=std::io::BufReader::new(pipe).read_line(&mut line);
                let ready=k::ses_cli_ready(line.as_bytes()).unwrap();
                if ready.tag==0 {Ok(())}else{
                    let reason=&line[(ready.value>>32) as usize..][..ready.value as u32 as usize];
                    Err(explained(ids::SESSION_NO_APP,format!("the session did not start: {reason}")))
                }
            },
            7=>ask(client.as_ref().unwrap(),Op::Url,pick!(Answer::Url, u=>u)).map(drop),
            8=>crate::id(path).and_then(|id|Client::connect(&path.join(".exact").join(id)))
                .map(|c|client=Some(c)).map_err(|_|not_running()),
            9=>app_at(path).map(drop),
            10=>{let _=child.as_mut().unwrap().wait(); Ok(())},
            _=>unreachable!(),
        };
        let status=reply.is_err() as u32;
        if let Err(d)=reply {error=Some(d)}
        q=complete(&q,status);
    }
}
fn attach(app:&Path)->Result<Client,Diagnostic>{
    connection(app,k::ses_cli_begin(1,1,false).unwrap())
}
fn start(app:&Path)->Result<Client,Diagnostic>{
    connection(app,k::ses_cli_begin(1,1,true).unwrap())
}

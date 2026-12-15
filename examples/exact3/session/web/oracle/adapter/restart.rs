fn sw_resource(port: u64) -> String {
    let mut bytes=[0;25];
    let n=k::sw_resource(port,&mut bytes).unwrap();
    assert!(n>0);
    String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
}

impl Web {
    fn sw_restart_driver(&mut self) -> Result<(),String> {
        let mut last=0;
        let mut spawned=None;
        let mut retired=None;
        let mut reply=None;
        let mut claim=None;
        let mut failure=None;
        loop {
            last=k::sw_restart(last,failure.is_none()).unwrap();
            let done=match last {
                0=>return Ok(()),
                1=>Self::spawn(
                    &self.helper,&self.dir,
                    self.dir.file_name().unwrap().to_str().unwrap(),
                    self.launched_sources.revision(),
                    self.replacement.as_ref().map_or("publication",PublicationDir::name),
                ).map(|p|spawned=Some(p)),
                2=>{
                    let (child,input,output)=spawned.take().unwrap();
                    self.input=input;
                    self.output=output;
                    self.pipe_failed=false;
                    retired=Some(std::mem::replace(&mut self.child,child));
                    Ok(())
                }
                3=>retired.as_mut().unwrap().wait().map(drop)
                    .map_err(|e|format!("Reap the retired web helper: {e}")),
                4=>self.read().map(|v|reply=Some(v)),
                5=>self.claim_port(reply.as_ref().unwrap()["port"].as_u64()).map(|p|claim=Some(p)),
                6=>{self.replace_port(claim.take().unwrap());Ok(())}
                7=>return Err(failure.unwrap()),
                _=>unreachable!(),
            };
            failure=done.err();
        }
    }
}

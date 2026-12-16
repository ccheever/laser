fn artifact_output(r:&Output,log:u64)->[u64;6]{
    [r.success as u64,r.timed_out as u64,r.code.map_or(u32::MAX as u64,|v|v as u32 as u64),
        log,r.elapsed_ms,r.cpu_ms]
}

fn folded(rows:&mut Vec<u64>,total:&mut Output,run:&Output,docs:bool)->bool{
    let part=u32::try_from(rows.len()/6).unwrap();
    rows.extend(artifact_output(run,part as u64));
    let mut status=art_abi::lo_artifacts_accumulate(rows,part,docs,true).unwrap();
    if status==2 {
        // Only time overflow can fail on these well-formed Unix rows.
        let _overflow=std::hint::black_box(u64::MAX)+1;
        status=art_abi::lo_artifacts_accumulate(rows,part,docs,false).unwrap();
    }
    assert!(status<=1);
    total.success=rows[0]!=0;
    total.timed_out=rows[1]!=0;
    total.code=(rows[2]!=u32::MAX as u64).then_some(rows[2] as i32);
    total.elapsed_ms=rows[4];
    total.cpu_ms=rows[5];
    status==1
}

fn artifact_effect(guard: &Guard, shell: Option<(&str,Instant)>) -> Result<Output,String> {
    let mut state=[0;20];
    let mut reply=[0;6];
    let mut action=0;
    let (operation,input)=shell.map_or((4,&b""[..]),|(s,_)|(6,s.as_bytes()));
    let mut bytes=vec![0;input.len()+32];
    let mut output=Ok(Output::default());
    let mut cleanup=Ok(());
    loop {
        let op=art_abi::lo_artifacts_step(action,operation,input,&mut state,&mut bytes,&reply).unwrap();
        reply=[state[1],0,0,state[2],state[3],0];
        match op {
            12=>{
                let mut args=std::str::from_utf8(&bytes[..state[8] as usize]).unwrap().split('\0');
                let mut command=Command::new(args.next().unwrap());
                command.args(args).current_dir(&guard.root);
                guard.environment(&mut command);
                output=program(command,shell.unwrap().1);
                if output.is_err() {reply[2]=1}
            }
            20=>{
                cleanup=crate::process::reap_child_groups(&guard.directory.path().join("groups"));
                if cleanup.is_err(){reply[2]=2}
            }
            0=>{
                if state[15]==2 {cleanup?;}
                if state[15]>2 {return Err(format!("artifact command refused: {}",state[15]))}
                return output
            }
            _=>unreachable!(),
        }
        action=1;
    }
}

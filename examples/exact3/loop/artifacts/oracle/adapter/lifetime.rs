fn folded(total: &mut Output, run: &Output, docs: bool) -> bool {
    let words = |r:&Output| [r.success as u64,r.timed_out as u64,
        r.code.map_or(u64::MAX,|v|v as u32 as u64),r.elapsed_ms,r.cpu_ms];
    let mut output=words(total);
    let status=match art_abi::lo_artifacts_accumulate(&mut output,&words(run),docs,true) {
        Err(art_abi::LaserError::OverflowTrap)=>{
            let _overflow=std::hint::black_box(u64::MAX)+1;
            output=words(total);
            art_abi::lo_artifacts_accumulate(&mut output,&words(run),docs,false).unwrap()
        }
        v=>v.unwrap(),
    };
    assert!(status<=1);
    total.success=output[0]!=0;
    total.timed_out=output[1]!=0;
    total.code=(output[2]!=u64::MAX).then_some(output[2] as i32);
    total.elapsed_ms=output[3];
    total.cpu_ms=output[4];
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

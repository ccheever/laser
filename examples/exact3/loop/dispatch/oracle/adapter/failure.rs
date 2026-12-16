    let (timeout,reason,log,prefix)=match error {
        PhaseError::Failure(reason,log)=>(false,reason,log,""),
        PhaseError::TimedOut(log,prefix)=>(true,String::new(),Some(log),prefix)
    };
    let mut dst=vec![0;32000+reason.len()];
    let mut result=[0;6];
    let n=super::lo_port::binding::ffi::lo_dispatch_failure(phase as u32,timeout,log.is_some(),false,
        self.allowance.as_secs_f64().to_bits(),self.began.elapsed().as_secs_f64().to_bits(),
        reason.as_bytes(),log.as_deref().unwrap_or_default().as_bytes(),prefix.as_bytes(),&mut result,&mut dst).unwrap();
    assert_ne!(n,u32::MAX);
    dst.truncate(n as usize);
    command.status=["not_started","passed","failed","timed-out","skipped","interrupted"][result[0] as usize].into();
    command.log_tail=Some(String::from_utf8(dst).unwrap());
    if result[0]==3 {
        command.exit_code=None;
        command.budget_judged=false;
        command.timeout=Some(Timeout{phase:[Phase::Preparation,Phase::Run][result[3] as usize],
            deadline_seconds:f64::from_bits(result[4]),elapsed_seconds:f64::from_bits(result[5])});
    }
    if result[1]!=0 {command.capture.save(log.as_ref().unwrap());}
    result[2]!=0

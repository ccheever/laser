    let opened=Mount::open(host,device,notices,launch);
    let (mut mount,mut refusal,completion)=match opened {
        Ok(Some(m))=>(Some(m),None,1),
        Ok(None)=>(None,None,0),
        Err(why)=>(None,Some(why),2),
    };
    let mut completion=completion;
    let mut wants=false;
    'serve: loop {
        let mut actions=[0;3];
        let n=k::aw_run(completion,wants,&mut actions).unwrap();
        for &action in &actions[..n as usize] {
            match action {
                1=>status.ready.store(true,Ordering::SeqCst),
                11=>{
                    wants=status.wants_gamepad.load(Ordering::SeqCst);
                    completion=9;
                    continue 'serve;
                }
                2=>status.refuse(refusal.as_ref().unwrap().clone()),
                3=>status.report_terminal_fault(&refusal.take().unwrap().0),
                4=>wake(),
                5=>{
                    if let Err(failed)=mount.as_mut().unwrap().run(REST_BOUND) {
                        let mut effects=[0;3];
                        let n=k::aw_run(3,false,&mut effects).unwrap();
                        for &op in &effects[..n as usize] {
                            match op {3=>status.report_terminal_fault(&failed.why.0),_=>unreachable!()}
                        }
                    }
                }
                _=>unreachable!(),
            }
        }
        break;
    }
